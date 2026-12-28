use super::{InputCaps, InputChannel, Io, MapActivationRequest, MapEntries, MapEntry, Output};
use std::collections::BTreeMap;

/// A change to the mapping is not permitted by the inputs and outputs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ConstraintError {
    /// The output doesn't exist
    #[error("output {output:?} does not exist")]
    UnknownOutput {
        /// ID of the output
        output: String,
    },
    /// The output doesn't have a channel with this index
    #[error("output {output:?} does not have a channel {channel}")]
    UnknownOutputChannel {
        /// ID of the output
        output: String,
        /// Index of the output channel
        channel: u32,
    },
    /// The input doesn't exist
    #[error("input {input:?} does not exist")]
    UnknownInput {
        /// ID of the input
        input: String,
    },
    /// The input doesn't have a channel with this index
    #[error("input {input:?} does not have a channel {channel}")]
    UnknownInputChannel {
        /// ID of the input
        input: String,
        /// Index of the input channel
        channel: u32,
    },
    /// The output doesn't support the input
    #[error("output {output:?}, channel {channel}: input {input:?} can't be routed to this output")]
    NotRoutable {
        /// ID of the output
        output: String,
        /// Index of the output channel
        channel: u32,
        /// ID of the input
        input: String,
    },
    /// The output doesn't support unrouted channels
    #[error("output {output:?}, channel {channel}: channels of this output can't be unrouted")]
    Unrouted {
        /// ID of the output
        output: String,
        /// Index of the output channel
        channel: u32,
    },
    /// The input doesn't support reordering, but the offset between the indices of input and output
    /// channels is not the same for all of its channels
    #[error(
        "output {output:?}, channel {channel}: channels of input {input:?} can't be reordered, \
        but the offset differs from that of the preceding ones"
    )]
    Reordered {
        /// ID of the output
        output: String,
        /// Index of the first output channel with a different offset
        channel: u32,
        /// ID of the input
        input: String,
    },
    /// Only some of the channels of a block are routed to the output
    #[error(
        "output {output:?}: channels of input {input:?} can only be routed in blocks of \
        {block_size}, but the block starting at input channel {block_start} is incomplete"
    )]
    IncompleteBlock {
        /// ID of the output
        output: String,
        /// ID of the input
        input: String,
        /// Index of the first input channel of the block
        block_start: u32,
        /// Number of channels per block
        block_size: u32,
    },
}

impl MapActivationRequest {
    /// Checks whether the changes are permitted by the inputs and outputs.
    ///
    /// `io` is the response of the `/io` endpoint. `active` is the current mapping, i.e. the
    /// [`map`](super::ActiveMap::map) returned by the `/map/active` endpoint. It is needed because
    /// restrictions on reordering and blocks apply to the mapping which results from the changes,
    /// not to the changes themselves. If the activation is scheduled, the mapping may be a
    /// different one by the time the changes are applied.
    ///
    /// Returns the first problem found. Outputs which are not part of the request are not checked.
    ///
    /// The specification leaves some room for interpretation regarding [`InputCaps::block_size`].
    /// This method requires that all channels of a block are routed to an output equally often. If
    /// the input supports reordering, they may be in any order and at any position, but some
    /// devices may be more restrictive.
    ///
    /// This does not check whether an output is locked by another scheduled activation.
    pub fn check_constraints(&self, io: &Io, active: &MapEntries) -> Result<(), ConstraintError> {
        for (output_id, changes) in &self.action {
            let output =
                io.outputs
                    .get(output_id)
                    .ok_or_else(|| ConstraintError::UnknownOutput {
                        output: output_id.clone(),
                    })?;
            for (&channel, entry) in changes {
                check_entry(io, output_id, output, channel, entry)?;
            }

            // changes come last, so they take precedence
            let current = active.get(output_id).into_iter().flatten();
            let result = current.chain(changes).map(|(&c, entry)| (c, entry));
            let result: BTreeMap<u32, &MapEntry> = result.collect();
            check_input_caps(io, output_id, &result)?;
        }
        Ok(())
    }
}

/// Checks everything that doesn't depend on other channels.
fn check_entry(
    io: &Io,
    output_id: &str,
    output: &Output,
    channel: u32,
    entry: &MapEntry,
) -> Result<(), ConstraintError> {
    if channel as usize >= output.channels.len() {
        return Err(ConstraintError::UnknownOutputChannel {
            output: output_id.to_owned(),
            channel,
        });
    }

    let input_id = entry.source.as_ref().map(|source| &source.input);
    if let Some(InputChannel {
        input: input_id,
        channel_index,
    }) = &entry.source
    {
        let input = io
            .inputs
            .get(input_id)
            .ok_or_else(|| ConstraintError::UnknownInput {
                input: input_id.clone(),
            })?;
        if *channel_index as usize >= input.channels.len() {
            return Err(ConstraintError::UnknownInputChannel {
                input: input_id.clone(),
                channel: *channel_index,
            });
        }
    }

    if let Some(routable) = &output.caps.routable_inputs
        && !routable.iter().any(|id| id.as_ref() == input_id)
    {
        let output = output_id.to_owned();
        return Err(match input_id.cloned() {
            Some(input) => ConstraintError::NotRoutable {
                output,
                channel,
                input,
            },
            None => ConstraintError::Unrouted { output, channel },
        });
    }

    Ok(())
}

/// Checks the restrictions of all inputs which are routed to an output.
fn check_input_caps(
    io: &Io,
    output_id: &str,
    map: &BTreeMap<u32, &MapEntry>,
) -> Result<(), ConstraintError> {
    // pairs of output and input channel indices by input
    let mut routes: BTreeMap<&str, Vec<(u32, u32)>> = BTreeMap::new();
    for (&channel, entry) in map {
        if let Some(source) = &entry.source {
            let routes = routes.entry(&source.input).or_default();
            routes.push((channel, source.channel_index));
        }
    }

    for (input_id, routes) in routes {
        // the inputs of the changed channels are known to exist at this point
        let Some(input) = io.inputs.get(input_id) else {
            continue;
        };
        let InputCaps {
            reordering,
            block_size,
        } = input.caps;

        if !reordering {
            let offset = |(output, input): (u32, u32)| i64::from(output) - i64::from(input);
            if let Some(&(channel, _)) = routes.iter().find(|r| offset(**r) != offset(routes[0])) {
                return Err(ConstraintError::Reordered {
                    output: output_id.to_owned(),
                    channel,
                    input: input_id.to_owned(),
                });
            }
        }

        // how often each channel is routed, by block
        let mut blocks: BTreeMap<u32, BTreeMap<u32, usize>> = BTreeMap::new();
        for (_, channel) in routes {
            let block = blocks.entry(channel / block_size).or_default();
            *block.entry(channel).or_default() += 1;
        }
        for (block, channels) in blocks {
            let count = channels.values().next();
            let complete = channels.len() == block_size.get() as usize
                && channels.values().all(|c| Some(c) == count);
            if !complete {
                return Err(ConstraintError::IncompleteBlock {
                    output: output_id.to_owned(),
                    input: input_id.to_owned(),
                    block_start: block * block_size.get(),
                    block_size: block_size.get(),
                });
            }
        }
    }

    Ok(())
}

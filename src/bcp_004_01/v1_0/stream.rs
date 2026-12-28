use super::{ConstraintSet, Parameter, ParameterValue};
use crate::{
    common::Extensions,
    is_04::{
        self,
        v1_3::{VideoAttributes, VideoComponent},
    },
};
use serde::Serialize;
use std::collections::BTreeMap;

/// The parameters of a stream, which can be checked against [constraint sets](ConstraintSet).
///
/// Can be created from a source, flow and sender since IS-04 v1.1. All of them contribute different
/// parameters. If a parameter is part of both the source and the flow, that of the flow takes
/// precedence, so the source has to come first:
///
/// ```
/// # use nmos_rs::{bcp_004_01::v1_0::*, is_04::v1_3::*};
/// # fn example(source: Source, flow: Flow, sender: Sender) {
/// let stream = StreamParameters::from(&source).merge(&flow).merge(&sender);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StreamParameters(BTreeMap<Parameter, ParameterValue>);

impl StreamParameters {
    /// Without any parameters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a parameter, replacing the existing value.
    pub fn with(mut self, parameter: Parameter, value: impl Into<ParameterValue>) -> Self {
        self.insert(parameter, value);
        self
    }

    /// Adds all parameters of `other`, replacing existing values.
    pub fn merge(mut self, other: impl Into<Self>) -> Self {
        self.0.extend(other.into().0);
        self
    }

    /// Adds a parameter, replacing the existing value.
    pub fn insert(&mut self, parameter: Parameter, value: impl Into<ParameterValue>) {
        self.0.insert(parameter, value.into());
    }

    /// The value of a parameter, if known.
    pub fn get(&self, parameter: &Parameter) -> Option<&ParameterValue> {
        self.0.get(parameter)
    }

    /// All known parameters.
    pub fn iter(&self) -> impl Iterator<Item = (&Parameter, &ParameterValue)> {
        self.0.iter()
    }

    /// Adds a value by means of its JSON representation, unless it is not a valid parameter.
    fn insert_json(&mut self, parameter: Parameter, value: impl Serialize) {
        let value = serde_json::to_value(value).and_then(serde_json::from_value::<ParameterValue>);
        if let Ok(value) = value {
            self.insert(parameter, value);
        }
    }

    /// Adds attributes which are not part of IS-04, but of the NMOS Parameter Registers.
    fn insert_extensions(&mut self, extensions: &Extensions, names: &[(&str, Parameter)]) {
        for (name, parameter) in names {
            if let Some(value) = extensions.get(*name) {
                self.insert_json(parameter.clone(), value);
            }
        }
    }

    fn insert_video(&mut self, video: &VideoAttributes, components: &[VideoComponent]) {
        self.insert(Parameter::FrameWidth, video.frame_width);
        self.insert(Parameter::FrameHeight, video.frame_height);
        let interlace_mode = video.interlace_mode.unwrap_or_default();
        self.insert_json(Parameter::InterlaceMode, interlace_mode);
        self.insert(Parameter::Colorspace, video.colorspace.as_str());
        let transfer = video.transfer_characteristic.clone().unwrap_or_default();
        self.insert(Parameter::TransferCharacteristic, transfer.as_str());

        if let Some(sampling) = color_sampling(components) {
            self.insert(Parameter::ColorSampling, sampling);
        }
        if let Some(first) = components.first()
            && components.iter().all(|c| c.bit_depth == first.bit_depth)
        {
            self.insert(Parameter::ComponentDepth, first.bit_depth);
        }
    }
}

/// The color (sub-)sampling according to SMPTE ST 2110-20.
fn color_sampling(components: &[VideoComponent]) -> Option<String> {
    let find = |name: &str| components.iter().find(|c| c.name.as_str() == name);
    let size = |c: &VideoComponent| (c.width, c.height);
    // all components with these names exist and there are no others
    let all = |names: &[&str]| -> Option<Vec<(u32, u32)>> {
        if names.len() != components.len() {
            return None;
        }
        names.iter().map(|name| find(name).map(size)).collect()
    };

    for (names, sampling) in [
        (&["R", "G", "B"][..], "RGB"),
        (&["R", "G", "B", "A"], "RGBA"),
        (&["X", "Y", "Z"], "XYZ"),
        (&["Key"], "KEY"),
    ] {
        if let Some(sizes) = all(names) {
            let equal = sizes.iter().all(|size| *size == sizes[0]);
            return equal.then(|| sampling.to_owned());
        }
    }

    for (names, sampling) in [
        (["Y", "Cb", "Cr"], "YCbCr"),
        (["Yc", "Cbc", "Crc"], "CLYCbCr"),
        (["I", "Ct", "Cp"], "ICtCp"),
    ] {
        if let Some(sizes) = all(&names) {
            let (width, height) = sizes[0];
            let chroma = sizes[1];
            if sizes[2] != chroma {
                return None;
            }
            let is = |x: u64, y: u64| {
                u64::from(chroma.0) * x == u64::from(width)
                    && u64::from(chroma.1) * y == u64::from(height)
            };
            let ratio = match () {
                () if is(1, 1) => "4:4:4",
                () if is(2, 1) => "4:2:2",
                () if is(2, 2) => "4:2:0",
                () if is(4, 1) => "4:1:1",
                () => return None,
            };
            return Some(format!("{sampling}-{ratio}"));
        }
    }

    None
}

macro_rules! impl_from_source {
    ($($version:ident),+) => {
        $(
            impl From<&is_04::$version::Source> for StreamParameters {
                fn from(source: &is_04::$version::Source) -> Self {
                    let mut stream = Self::new();
                    if let Some(grain_rate) = source.grain_rate {
                        stream.insert(Parameter::GrainRate, grain_rate);
                    }
                    if let is_04::$version::SourceDetails::Audio(audio) = &source.details {
                        stream.insert(Parameter::ChannelCount, audio.channels.len() as u64);
                    }
                    stream
                }
            }
        )+
    };
}
// the types in v1.2 are the same as in v1.1
impl_from_source!(v1_1, v1_3);

macro_rules! impl_from_flow {
    ($($version:ident $(, $json:ident)?;)+) => {
        $(
            impl From<&is_04::$version::Flow> for StreamParameters {
                fn from(flow: &is_04::$version::Flow) -> Self {
                    use is_04::$version::FlowDetails;

                    let mut stream = Self::new();
                    stream.insert(Parameter::MediaType, flow.media_type().as_str());
                    if let Some(grain_rate) = flow.grain_rate {
                        stream.insert(Parameter::GrainRate, grain_rate);
                    }
                    match &flow.details {
                        FlowDetails::RawVideo(video) => {
                            stream.insert_video(&video.video, &video.components);
                        }
                        FlowDetails::CodedVideo(video) => {
                            // specified by BCP-006-01
                            let components = video.extensions.get("components").cloned();
                            let components = components
                                .and_then(|c| serde_json::from_value::<Vec<VideoComponent>>(c).ok());
                            stream.insert_video(&video.video, &components.unwrap_or_default());
                        }
                        FlowDetails::RawAudio(audio) => {
                            stream.insert(Parameter::SampleRate, audio.sample_rate);
                            stream.insert(Parameter::SampleDepth, audio.bit_depth);
                        }
                        FlowDetails::CodedAudio(audio) => {
                            stream.insert(Parameter::SampleRate, audio.sample_rate);
                        }
                        $(
                            FlowDetails::$json(json) => {
                                if let Some(event_type) = &json.event_type {
                                    stream.insert(Parameter::EventType, event_type.as_str());
                                }
                            }
                        )?
                        FlowDetails::SdiAncillary(_) | FlowDetails::Data(_) | FlowDetails::Mux(_) => {}
                    }
                    stream.insert_extensions(
                        flow.extensions(),
                        &[
                            ("component_range", Parameter::ComponentRange),
                            ("bit_rate", Parameter::FormatBitRate),
                            ("profile", Parameter::Profile),
                            ("level", Parameter::Level),
                            ("sublevel", Parameter::Sublevel),
                        ],
                    );
                    stream
                }
            }
        )+
    };
}
impl_from_flow!(v1_1; v1_3, Json;);

macro_rules! impl_from_sender {
    ($($version:ident),+) => {
        $(
            impl From<&is_04::$version::Sender> for StreamParameters {
                fn from(sender: &is_04::$version::Sender) -> Self {
                    let mut stream = Self::new();
                    stream.insert_extensions(
                        &sender.extensions,
                        &[
                            ("bit_rate", Parameter::TransportBitRate),
                            ("packet_transmission_mode", Parameter::PacketTransmissionMode),
                            ("st2110_21_sender_type", Parameter::St2110_21SenderType),
                            ("hkep", Parameter::Hkep),
                            ("privacy", Parameter::Privacy),
                        ],
                    );
                    stream
                }
            }
        )+
    };
}
impl_from_sender!(v1_1, v1_2, v1_3);

/// The result of checking a stream against a [`ConstraintSet`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Evaluation {
    /// Parameters whose value is not permitted
    pub violated: Vec<Parameter>,
    /// Parameters which are constrained, but whose value is either not known or not comparable
    pub unknown: Vec<Parameter>,
}

impl Evaluation {
    /// Whether no constraint is violated. Parameters which couldn't be checked are ignored, as
    /// recommended by the specification.
    pub fn is_satisfied(&self) -> bool {
        self.violated.is_empty()
    }

    /// Whether all constraints could be checked and none of them is violated.
    pub fn is_fully_satisfied(&self) -> bool {
        self.is_satisfied() && self.unknown.is_empty()
    }
}

impl ConstraintSet {
    /// Checks a stream against all constraints, regardless of whether this constraint set is
    /// [enabled](Self::is_enabled).
    ///
    /// Media types are not case sensitive, and event types may contain a wildcard according to
    /// IS-07. Numbers are compared exactly. This may be an issue in case of the packet time, which is
    /// rounded in some SDP files, e.g. to 0.12 or 0.33.
    pub fn evaluate(&self, stream: &StreamParameters) -> Evaluation {
        let mut evaluation = Evaluation::default();
        for (parameter, constraint) in &self.constraints {
            let compare = match parameter {
                Parameter::MediaType => ParameterValue::compare_media_types,
                Parameter::EventType => ParameterValue::compare_event_types,
                _ => ParameterValue::compare,
            };
            let permitted = match stream.get(parameter) {
                Some(value) => constraint.permits_by(value, compare),
                None if constraint.is_unconstrained() => Some(true),
                None => None,
            };
            match permitted {
                Some(true) => {}
                Some(false) => evaluation.violated.push(parameter.clone()),
                None => evaluation.unknown.push(parameter.clone()),
            }
        }
        evaluation
    }
}

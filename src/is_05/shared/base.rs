/// The response to `GET /`.
pub const BASE: [&str; 2] = ["bulk/", "single/"];

/// The response to `GET /bulk`.
pub const BULK: [&str; 2] = ["senders/", "receivers/"];

/// The response to `GET /single`.
pub const SINGLE: [&str; 2] = ["senders/", "receivers/"];

/// The response to `GET /single/senders/{senderId}` since v1.1.
pub const SENDER: [&str; 5] = [
    "constraints/",
    "staged/",
    "active/",
    "transportfile/",
    "transporttype/",
];

/// The response to `GET /single/receivers/{receiverId}` since v1.1.
pub const RECEIVER: [&str; 4] = ["constraints/", "staged/", "active/", "transporttype/"];

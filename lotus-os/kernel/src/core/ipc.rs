
// IPC: Simple message passing
#[derive(Clone, Copy)]
pub struct Message {
    pub sender: u32,
    pub receiver: u32,
    pub type_: u32,
    pub data: [u64; 4], // 32 bytes of data
}

pub struct IpcChannel {
    pub owner: u32,
    // Buffer would go here
}

pub fn send(msg: Message) -> bool {
    // TODO: Queue message for receiver
    true
}

pub fn receive() -> Option<Message> {
    // TODO: Dequeue message
    None
}

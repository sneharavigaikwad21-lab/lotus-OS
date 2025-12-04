// kernel/src/core/ipc.rs

use alloc::collections::{VecDeque, BTreeMap};
use spin::Mutex;
use crate::core::process::Pid;
use alloc::vec::Vec; // For payload management if needed

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct IpcMessage {
    pub sender_pid: Pid,
    pub receiver_pid: Pid,
    pub msg_type: u32,
    pub arg1: u32,
    pub arg2: u32,
    pub arg3: u32,
    pub payload: [u8; 256],
    pub payload_len: usize,
    pub timestamp: u64,
}

impl IpcMessage {
    pub fn new(sender: Pid, receiver: Pid, msg_type: u32) -> Self {
        IpcMessage {
            sender_pid: sender,
            receiver_pid: receiver,
            msg_type,
            arg1: 0, arg2: 0, arg3: 0,
            payload: [0; 256],
            payload_len: 0,
            timestamp: 0, // TODO: Get real time
        }
    }

    pub fn with_args(sender: Pid, receiver: Pid, msg_type: u32, a1: u32, a2: u32, a3: u32) -> Self {
        let mut msg = IpcMessage::new(sender, receiver, msg_type);
        msg.arg1 = a1;
        msg.arg2 = a2;
        msg.arg3 = a3;
        msg
    }
}

pub struct IpcQueue {
    pub incoming: VecDeque<IpcMessage>,
}

impl IpcQueue {
    pub fn new() -> Self {
        IpcQueue {
            incoming: VecDeque::new(),
        }
    }

    pub fn send(&mut self, msg: IpcMessage) -> Result<(), &'static str> {
        if self.incoming.len() >= 100 { // Max queue size
            return Err("Queue full");
        }
        self.incoming.push_back(msg);
        Ok(())
    }

    pub fn receive(&mut self) -> Option<IpcMessage> {
        self.incoming.pop_front()
    }

    pub fn has_messages(&self) -> bool {
        !self.incoming.is_empty()
    }
}

pub struct IpcRouter {
    queues: BTreeMap<Pid, IpcQueue>,
}

impl IpcRouter {
    pub const fn new() -> Self {
        IpcRouter {
            queues: BTreeMap::new(),
        }
    }

    pub fn send(&mut self, dest_pid: Pid, msg: IpcMessage) -> Result<(), i32> {
        // Ensure queue exists
        if !self.queues.contains_key(&dest_pid) {
            self.queues.insert(dest_pid, IpcQueue::new());
        }

        if let Some(queue) = self.queues.get_mut(&dest_pid) {
            match queue.send(msg) {
                Ok(_) => Ok(()),
                Err(_) => Err(-105), // ENOBUFS
            }
        } else {
            Err(-22) // EINVAL
        }
    }

    pub fn receive(&mut self, pid: Pid) -> Option<IpcMessage> {
        if let Some(queue) = self.queues.get_mut(&pid) {
            queue.receive()
        } else {
            None
        }
    }
}

pub static IPC_ROUTER: Mutex<IpcRouter> = Mutex::new(IpcRouter::new());

// System call helpers
pub fn sys_ipc_send(dest_pid: Pid, msg: IpcMessage) -> Result<(), i32> {
    IPC_ROUTER.lock().send(dest_pid, msg)
}

pub fn sys_ipc_receive(pid: Pid) -> Option<IpcMessage> {
    IPC_ROUTER.lock().receive(pid)
}

pub fn sys_ipc_try_receive(pid: Pid) -> Result<Option<IpcMessage>, i32> {
    Ok(IPC_ROUTER.lock().receive(pid))
}

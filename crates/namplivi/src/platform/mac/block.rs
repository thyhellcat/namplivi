//! The Objective-C blocks AppKit and AVFoundation call back, as the blocks' ABI lays them out.

use std::ffi::c_void;

#[repr(C)]
struct Descriptor {
    reserved: usize,
    size: usize,
}

static DESCRIPTOR: Descriptor = Descriptor {
    reserved: 0,
    size: size_of::<Block>(),
};

/// `BLOCK_IS_GLOBAL`: the runtime neither copies nor frees it.
const GLOBAL: i32 = 1 << 28;

#[link(name = "System")]
unsafe extern "C" {
    static _NSConcreteGlobalBlock: [*const c_void; 32];
}

/// A block that captures nothing, to be kept in a static.
#[repr(C)]
pub struct Block {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: *const c_void,
    descriptor: *const Descriptor,
}

// SAFETY: never written, and it points to statics and to code alone.
unsafe impl Sync for Block {}

impl Block {
    /// The block that runs `invoke`.
    ///
    /// # Safety
    ///
    /// `invoke` is an `extern "C"` function that takes the block, then the arguments the block is
    /// called with, and returns what the block returns.
    pub const unsafe fn global(invoke: *const c_void) -> Block {
        Block {
            isa: (&raw const _NSConcreteGlobalBlock).cast(),
            flags: GLOBAL,
            reserved: 0,
            invoke,
            descriptor: &raw const DESCRIPTOR,
        }
    }
}

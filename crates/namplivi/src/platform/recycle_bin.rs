//! Windows' Recycle Bin, through the shell's `IFileOperation`.
//!
//! `SHFileOperation` erases for good, without a word, what is on a volume that has no bin, even
//! asked to warn first (measured on a network share). `IFileOperation` tells a sink, before each
//! item, whether it goes to the bin: the sink here refuses the others.

use std::cell::Cell;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use namplivi_core::text::t;

use super::com::{self, Guid};

type Result32 = i32;

const UNKNOWN: Guid = Guid(0, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
/// `CLSID_FileOperation`.
const FILE_OPERATION: Guid = Guid(
    0x3AD0_5575,
    0x8857,
    0x4850,
    [0x92, 0x77, 0x11, 0xB8, 0x5B, 0xDB, 0x8E, 0x09],
);
/// `IID_IFileOperation`.
const I_FILE_OPERATION: Guid = Guid(
    0x947A_AB5F,
    0x0A5C,
    0x4C13,
    [0xB4, 0xD6, 0x4B, 0xF7, 0x83, 0x6F, 0xC9, 0xF8],
);
/// `IID_IFileOperationProgressSink`.
const I_SINK: Guid = Guid(
    0x04B0_F1A7,
    0x9490,
    0x44BC,
    [0x96, 0xE1, 0x42, 0x96, 0xA3, 0x12, 0x52, 0xE2],
);
/// `IID_IShellItem`.
const I_SHELL_ITEM: Guid = Guid(
    0x4382_6D1E,
    0xE718,
    0x42EE,
    [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE],
);

const S_OK: Result32 = 0;
const E_NOINTERFACE: Result32 = 0x8000_4002_u32 as i32;
const E_ABORT: Result32 = 0x8000_4004_u32 as i32;

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHCreateItemFromParsingName(
        path: *const u16,
        context: *mut c_void,
        interface: *const Guid,
        item: *mut *mut c_void,
    ) -> Result32;
}

/// A COM object held, released when dropped.
struct Object(*mut c_void);

impl Object {
    /// The method at `index` of the object's table.
    ///
    /// # Safety
    ///
    /// `F` is the type of that method.
    unsafe fn method<F: Copy>(&self, index: usize) -> F {
        // SAFETY: a COM object begins with the address of its table of methods, each the size of a
        // pointer, as `F` is.
        unsafe {
            let table = *self.0.cast::<*const *const c_void>();
            std::mem::transmute_copy(&*table.add(index))
        }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: `IUnknown::Release`, the third method of every interface.
        unsafe {
            let release: unsafe extern "system" fn(*mut c_void) -> u32 = self.method(2);
            release(self.0);
        }
    }
}

/// The sink: an object on this function's stack, which outlives the operation.
#[repr(C)]
struct Sink {
    table: *const SinkTable,
    /// Whether an item was refused for want of a bin.
    no_bin: Cell<bool>,
}

type This = *mut Sink;

/// A method that looks at none of its arguments: on 64-bit Windows the caller alone answers for
/// them, so that one function stands for every such method, whatever it is given.
type Ignored = unsafe extern "system" fn(This) -> Result32;

/// `IFileOperationProgressSink`, its methods in their order.
#[repr(C)]
struct SinkTable {
    query: unsafe extern "system" fn(This, *const Guid, *mut *mut c_void) -> Result32,
    add_ref: unsafe extern "system" fn(This) -> u32,
    release: unsafe extern "system" fn(This) -> u32,
    /// `StartOperations`, `FinishOperations`, then before and after a rename, a move and a copy.
    before_the_deletions: [Ignored; 8],
    pre_delete: unsafe extern "system" fn(This, u32, *mut c_void) -> Result32,
    /// `PostDeleteItem`, before and after a new item, then the progress and its timer.
    after_the_deletions: [Ignored; 7],
}

static TABLE: SinkTable = SinkTable {
    query,
    add_ref: counted,
    release: counted,
    before_the_deletions: [nothing; 8],
    pre_delete,
    after_the_deletions: [nothing; 7],
};

unsafe extern "system" fn query(this: This, asked: *const Guid, out: *mut *mut c_void) -> Result32 {
    // SAFETY: the caller's pointers, as COM requires them.
    unsafe {
        let known = [UNKNOWN, I_SINK].contains(&*asked);
        *out = if known {
            this.cast()
        } else {
            std::ptr::null_mut()
        };
        if known { S_OK } else { E_NOINTERFACE }
    }
}

/// The sink lives as long as the call that uses it: nothing counts its holders.
unsafe extern "system" fn counted(_: This) -> u32 {
    1
}

unsafe extern "system" fn nothing(_: This) -> Result32 {
    S_OK
}

unsafe extern "system" fn pre_delete(this: This, flags: u32, _: *mut c_void) -> Result32 {
    /// Absent for an item the bin cannot take.
    const TSF_DELETE_RECYCLE_IF_POSSIBLE: u32 = 0x80;
    if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE != 0 {
        return S_OK;
    }
    // SAFETY: the sink `take` gave, alive during the operation.
    unsafe { (*this).no_bin.set(true) };
    E_ABORT
}

/// Moves `folder` to the bin, or says why it stays.
pub fn take(folder: &Path, owner: *mut c_void) -> Result<(), String> {
    let path = std::path::absolute(folder).map_err(|e| e.to_string())?;
    let sink = Sink {
        table: &TABLE,
        no_bin: Cell::new(false),
    };
    let result = delete(&path, owner, &sink);
    if sink.no_bin.get() {
        return Err(t("the Recycle Bin cannot take it"));
    }
    match result {
        Ok(()) if !path.exists() => Ok(()),
        // An error of the system, which puts it into words.
        Err(code) if code as u32 >> 16 == 0x8007 => {
            Err(std::io::Error::from_raw_os_error(code & 0xFFFF).to_string())
        }
        _ => Err(t("the system refused")),
    }
}

/// Asks the shell for the deletion of `path`, which `sink` may refuse.
fn delete(path: &Path, owner: *mut c_void, sink: &Sink) -> Result<(), Result32> {
    const FOF_SILENT: u32 = 0x4;
    const FOF_NOCONFIRMATION: u32 = 0x10;
    const FOF_ALLOWUNDO: u32 = 0x40;
    const FOF_NOERRORUI: u32 = 0x400;
    const FOFX_EARLYFAILURE: u32 = 0x0010_0000;
    /// The places of `IFileOperation`'s methods in its table.
    const SET_OPERATION_FLAGS: usize = 5;
    const SET_OWNER_WINDOW: usize = 9;
    const DELETE_ITEM: usize = 18;
    const PERFORM_OPERATIONS: usize = 21;
    let done = |code: Result32| if code < 0 { Err(code) } else { Ok(()) };
    // SAFETY: the shell's documented interfaces, on the interface thread, where wxWidgets has
    // started COM: each method called at its place with its own signature, every object released by
    // `Object`, and the sink alive until the operation, which is synchronous, is over.
    unsafe {
        let operation = Object(com::create(&FILE_OPERATION, &I_FILE_OPERATION)?);
        let set_flags: unsafe extern "system" fn(*mut c_void, u32) -> Result32 =
            operation.method(SET_OPERATION_FLAGS);
        done(set_flags(
            operation.0,
            FOF_SILENT | FOF_NOCONFIRMATION | FOF_ALLOWUNDO | FOF_NOERRORUI | FOFX_EARLYFAILURE,
        ))?;
        let set_owner: unsafe extern "system" fn(*mut c_void, *mut c_void) -> Result32 =
            operation.method(SET_OWNER_WINDOW);
        done(set_owner(operation.0, owner))?;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut object = std::ptr::null_mut();
        done(SHCreateItemFromParsingName(
            wide.as_ptr(),
            std::ptr::null_mut(),
            &I_SHELL_ITEM,
            &mut object,
        ))?;
        let item = Object(object);
        let delete_item: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const Sink,
        ) -> Result32 = operation.method(DELETE_ITEM);
        done(delete_item(operation.0, item.0, sink))?;
        let perform: unsafe extern "system" fn(*mut c_void) -> Result32 =
            operation.method(PERFORM_OPERATIONS);
        done(perform(operation.0))
    }
}

// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/siginfo_t.h

use crate::lib::x86_64_linux_gnu::bits::types::sigval_t::sigval;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t {
    pub si_signo: i32,
    pub si_errno: i32,
    pub si_code: i32,
    pub __pad0: i32,
    pub _sifields: SiginfoTUnion,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct SiginfoTUnion {
    pub _pad: [i32; 128 / size_of::<i32>() - 4],
}

impl SiginfoTUnion {
    /// kill().
    #[inline(always)]
    pub unsafe fn _kill(&self) -> Ptr<SiginfoTUnionStruct> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct)
    }

    /// POSIX.1b timers.
    #[inline(always)]
    pub unsafe fn _timer(&self) -> Ptr<SiginfoTUnionStruct_2> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_2)
    }

    /// POSIX.1b signals.
    #[inline(always)]
    pub unsafe fn _rt(&self) -> Ptr<SiginfoTUnionStruct_3> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_3)
    }

    /// SIGCHLD.
    #[inline(always)]
    pub unsafe fn _sigchld(&self) -> Ptr<SiginfoTUnionStruct_4> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_4)
    }

    /// SIGILL, SIGFPE, SIGSEGV, SIGBUS.
    #[inline(always)]
    pub unsafe fn _sigfault(&self) -> Ptr<SiginfoTUnionStruct_5> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_5)
    }

    /// SIGPOLL.
    #[inline(always)]
    pub unsafe fn _sigpoll(&self) -> Ptr<SiginfoTUnionStruct_6> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_6)
    }

    // SIGSYS.

    #[inline(always)]
    pub unsafe fn _sigsys(&self) -> Ptr<SiginfoTUnionStruct_7> {
        Ptr::new(&raw const self._pad as *mut SiginfoTUnionStruct_7)
    }
}

/// kill().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct {
    pub si_pid: i32,
    pub si_uid: u32,
}

/// POSIX.1b timers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_2 {
    pub si_tid: i32,
    pub si_overrun: i32,
    pub si_sigval: sigval,
}

/// POSIX.1b signals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_3 {
    pub si_pid: i32,
    pub si_uid: u32,
    pub si_sigval: sigval,
}

/// SIGCHLD.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_4 {
    pub si_pid: i32,
    pub si_uid: u32,
    pub si_status: i32,
    pub si_utime: isize,
    pub si_stime: isize,
}

/// SIGILL, SIGFPE, SIGSEGV, SIGBUS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_5 {
    pub si_addr: Ptr<rt::c_void>,
    /// Valid LSB of the reported address.
    pub si_addr_lsb: i16,
    pub _bounds: StructUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructUnion {
    /// used when si_code=SEGV_BNDERR
    pub _addr_bnd: StructUnionStruct,
}

impl StructUnion {
    /// used when si_code=SEGV_PKUERR
    #[inline(always)]
    pub unsafe fn _pkey(&self) -> Ptr<u32> { Ptr::new(&raw const self._addr_bnd as *mut u32) }
}

/// used when si_code=SEGV_BNDERR
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructUnionStruct {
    pub _lower: Ptr<rt::c_void>,
    pub _upper: Ptr<rt::c_void>,
}

/// SIGPOLL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_6 {
    pub si_band: isize,
    pub si_fd: i32,
}

// SIGSYS.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SiginfoTUnionStruct_7 {
    pub _call_addr: Ptr<rt::c_void>,
    pub _syscall: i32,
    /// AUDIT_ARCH_* of syscall.
    pub _arch: u32,
}

// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/siginfo_t.h

use crate::lib::x86_64_linux_gnu::bits::types::__sigval_t::sigval;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t {
    pub si_signo: i32,
    pub si_errno: i32,
    pub si_code: i32,
    pub __pad0: i32,
    pub _sifields: siginfo_t_Union,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union {
    pub _pad: [i32; 128 / size_of::<i32>() - 4],
}

impl siginfo_t_Union {
    /// kill().
    #[inline(always)]
    pub unsafe fn _kill(&self) -> *mut siginfo_t_Union_Struct_56 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_56
    }

    /// POSIX.1b timers.
    #[inline(always)]
    pub unsafe fn _timer(&self) -> *mut siginfo_t_Union_Struct_63 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_63
    }

    /// POSIX.1b signals.
    #[inline(always)]
    pub unsafe fn _rt(&self) -> *mut siginfo_t_Union_Struct_71 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_71
    }

    /// SIGCHLD.
    #[inline(always)]
    pub unsafe fn _sigchld(&self) -> *mut siginfo_t_Union_Struct_79 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_79
    }

    /// SIGILL, SIGFPE, SIGSEGV, SIGBUS.
    #[inline(always)]
    pub unsafe fn _sigfault(&self) -> *mut siginfo_t_Union_Struct_89 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_89
    }

    /// SIGPOLL.
    #[inline(always)]
    pub unsafe fn _sigpoll(&self) -> *mut siginfo_t_Union_Struct_108 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_108
    }

    // SIGSYS.

    #[inline(always)]
    pub unsafe fn _sigsys(&self) -> *mut siginfo_t_Union_Struct_116 {
        &raw const self._pad as *mut siginfo_t_Union_Struct_116
    }
}

/// kill().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_56 {
    pub si_pid: i32,
    pub si_uid: u32,
}

/// POSIX.1b timers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_63 {
    pub si_tid: i32,
    pub si_overrun: i32,
    pub si_sigval: sigval,
}

/// POSIX.1b signals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_71 {
    pub si_pid: i32,
    pub si_uid: u32,
    pub si_sigval: sigval,
}

/// SIGCHLD.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_79 {
    pub si_pid: i32,
    pub si_uid: u32,
    pub si_status: i32,
    pub si_utime: isize,
    pub si_stime: isize,
}

/// SIGILL, SIGFPE, SIGSEGV, SIGBUS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_89 {
    pub si_addr: *mut rt::c_void,
    /// Valid LSB of the reported address.
    pub si_addr_lsb: i16,
    pub _bounds: siginfo_t_Union_Struct_Union,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_Union {
    /// used when si_code=SEGV_BNDERR
    pub _addr_bnd: siginfo_t_Union_Struct_Union_Struct,
}

impl siginfo_t_Union_Struct_Union {
    /// used when si_code=SEGV_PKUERR
    #[inline(always)]
    pub unsafe fn _pkey(&self) -> *mut u32 { &raw const self._addr_bnd as *mut u32 }
}

/// used when si_code=SEGV_BNDERR
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_Union_Struct {
    pub _lower: *mut rt::c_void,
    pub _upper: *mut rt::c_void,
}

/// SIGPOLL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_108 {
    pub si_band: isize,
    pub si_fd: i32,
}

// SIGSYS.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct siginfo_t_Union_Struct_116 {
    pub _call_addr: *mut rt::c_void,
    pub _syscall: i32,
    /// AUDIT_ARCH_* of syscall.
    pub _arch: u32,
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/subprocess.cc, experimental/redline/base/subprocess.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, environ, fcntl_c695b, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::__vector::vector::{vector_i8_ptr, vector_string};
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

/// Reads from `fd` into `out` until EOF, keeping at most `limit` bytes.
/// Returns false on EOF or error (i.e. when the fd should be closed).
pub unsafe fn DrainFd(fd: i32, out: *mut basic_string<i8>, limit: usize) -> bool {
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = read(fd, buffer as *mut rt::c_void, size_of::<[i8; 65536]>());
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            // keep open only if it would block
            return *__errno_location() == 11;
        }
        if n == 0 {
            return false;
        }
        if <basic_string<i8>>::__Cr_size_const_a6eef(out) < limit {
            <basic_string<i8>>::append_i8_ptr_usize(
                out,
                buffer as *const i8,
                (n as usize).min(limit.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(out))),
            );
        }
    }
}

pub unsafe fn SetNonBlocking(fd: i32) {
    let flags = fcntl_c695b(fd, 3, 0);
    if flags >= 0 {
        fcntl_c695b(fd, 4, flags | 0o4000);
    }
}

/// Runs `argv` (argv[0] is the executable path) with stdin from /dev/null,
/// capturing stdout and stderr (each truncated at `max_output_bytes`). Kills
/// the process group after `timeout_ms` milliseconds. Core dumps are disabled.
/// The child's environment is inherited; `extra_env` (KEY=VALUE) is appended.
pub unsafe fn RunSubprocess(
    ret: *mut SubprocessResult,
    argv: *const vector_string,
    timeout_ms: isize,
    extra_env: *const vector_string,
    max_output_bytes: usize,
) {
    SubprocessResult::ctor(ret);
    let _result = rt::guard(ret);
    if vector_string::empty(argv) {
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ret).error, c"empty argv".as_ptr());
        core::mem::forget(_result);
        return;
    }
    let mut out_pipe = rt::room!([i32; 2]);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(&raw mut out_pipe as *mut i32, 0o2000000) != 0 {
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(t_1.p(), c"pipe failed: %s".as_ptr(), rt::va!(strerror(*__errno_location())));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).error, t_1.live());
        }
        core::mem::forget(_result);
        return;
    }
    if pipe2(&raw mut err_pipe as *mut i32, 0o2000000) != 0 {
        let saved_errno = *__errno_location();
        close(out_pipe[0]);
        close(out_pipe[1]);
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(t_2.p(), c"pipe failed: %s".as_ptr(), rt::va!(strerror(saved_errno)));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).error, t_2.live());
        }
        core::mem::forget(_result);
        return;
    }
    let mut c_argv = vector_i8_ptr::new();
    let _c_argv = rt::guard(&raw mut c_argv);
    vector_i8_ptr::__Cr_reserve_usize_4df19(&raw mut c_argv, vector_string::size(argv).wrapping_add(1));
    for arg in rt::each(vector_string::begin_const(argv).__i_, vector_string::end_const(argv).__i_) {
        vector_i8_ptr::__Cr_push_back_T_780bf(
            &raw mut c_argv,
            <basic_string<i8>>::__Cr_c_str_const_e0295(arg) as *mut i8,
        );
    }
    vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut c_argv, std::ptr::null_mut::<i8>());
    let mut c_env = vector_i8_ptr::new();
    let _c_env = rt::guard(&raw mut c_env);
    let mut e = *environ.p();
    while !e.is_null() && !(*e).is_null() {
        vector_i8_ptr::__Cr_push_back_T_7444b(&raw mut c_env, *e);
        e = e.add(1);
    }
    for kv in rt::each(vector_string::begin_const(extra_env).__i_, vector_string::end_const(extra_env).__i_) {
        vector_i8_ptr::__Cr_push_back_T_780bf(
            &raw mut c_env,
            <basic_string<i8>>::__Cr_c_str_const_e0295(kv) as *mut i8,
        );
    }
    vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut c_env, std::ptr::null_mut::<i8>());
    rt::local!(actions, posix_spawn_file_actions_t);
    posix_spawn_file_actions_init(actions);
    posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_adddup2(actions, out_pipe[1], 1);
    posix_spawn_file_actions_adddup2(actions, err_pipe[1], 2);
    rt::local!(attr, posix_spawnattr_t);
    posix_spawnattr_init(attr);
    rt::local!(empty_set, __sigset_t);
    sigemptyset(empty_set);
    posix_spawnattr_setsigmask(attr, empty_set);
    rt::local!(default_set, __sigset_t);
    sigfillset(default_set);
    posix_spawnattr_setsigdefault(attr, default_set);
    // A new process group so that a timeout kill takes helper processes too.
    posix_spawnattr_setpgroup(attr, 0);
    posix_spawnattr_setflags(attr, 8 | 4 | 2);
    let mut pid: i32 = -1;
    let stopwatch = Stopwatch::new();
    let rc = posix_spawn(
        &raw mut pid,
        *vector_i8_ptr::op_index(&raw mut c_argv, 0),
        actions,
        attr,
        vector_i8_ptr::data(&raw mut c_argv),
        vector_i8_ptr::data(&raw mut c_env),
    );
    posix_spawn_file_actions_destroy(actions);
    posix_spawnattr_destroy(attr);
    close(out_pipe[1]);
    close(err_pipe[1]);
    if rc != 0 {
        close(out_pipe[0]);
        close(err_pipe[0]);
        {
            rt::temp!(t_3, basic_string<i8>);
            StringPrintf(
                t_3.p(),
                c"posix_spawn(%s) failed: %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(argv, 0)),
                    strerror(rc)
                ),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).error, t_3.live());
        }
        core::mem::forget(_result);
        return;
    }
    // No core dumps from children (they may crash on purpose). Setting this on
    // the child pid avoids racing with other threads or suppressing core dumps
    // for redline itself.
    let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>());
    (*ret).started = true;
    SetNonBlocking(out_pipe[0]);
    SetNonBlocking(err_pipe[0]);
    let mut fds: [i32; 2] = [out_pipe[0], err_pipe[0]];
    let mut sinks: [*mut basic_string<i8>; 2] = [&raw mut (*ret).stdout_data, &raw mut (*ret).stderr_data];
    let mut open_count: i32 = 2;
    let mut killed = false;
    while open_count > 0 {
        let mut pfds = rt::room!([pollfd; 2]);
        let mut n: i32 = 0;
        for i in 0..2i32 {
            if *(&raw mut fds as *mut i32).offset(i as isize) >= 0 {
                *(&raw mut pfds as *mut pollfd).offset(n as isize) =
                    pollfd { fd: *(&raw mut fds as *mut i32).offset(i as isize), events: 1, revents: 0 };
                n = n.wrapping_add(1);
            }
        }
        let elapsed_ms = (Stopwatch::ElapsedUs(&raw const stopwatch) / 1000) as isize;
        let wait_ms: i32 = if killed { 1000 } else { timeout_ms.wrapping_sub(elapsed_ms).max(0) as i32 };
        let ready = poll(&raw mut pfds as *mut pollfd, n as usize, wait_ms);
        if ready < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            break;
        }
        if ready == 0 {
            if killed {
                // give up waiting for output after a kill
                break;
            }
            // Timeout: kill the whole process group.
            kill(pid.wrapping_neg(), 9);
            kill(pid, 9);
            (*ret).timed_out = true;
            killed = true;
            continue;
        }
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < 2 {
            'next: {
                if *(&raw mut fds as *mut i32).offset(i as isize) < 0 {
                    break 'next;
                }
                let p = (&raw mut pfds as *mut pollfd).offset(j as isize) as *const pollfd;
                j = j.wrapping_add(1);
                if (*p).revents == 0 {
                    break 'next;
                }
                if !DrainFd(
                    *(&raw mut fds as *mut i32).offset(i as isize),
                    *(&raw mut sinks as *mut *mut basic_string<i8>).offset(i as isize),
                    max_output_bytes,
                ) {
                    close(*(&raw mut fds as *mut i32).offset(i as isize));
                    *(&raw mut fds as *mut i32).offset(i as isize) = -1;
                    open_count = open_count.wrapping_sub(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    for i in 0..2i32 {
        if *(&raw mut fds as *mut i32).offset(i as isize) >= 0 {
            close(*(&raw mut fds as *mut i32).offset(i as isize));
        }
    }
    let mut status: i32 = 0;
    while waitpid(pid, &raw mut status, 0) < 0 {
        if *__errno_location() != 4 {
            break;
        }
    }
    (*ret).elapsed_us = Stopwatch::ElapsedUs(&raw const stopwatch);
    if (status & 0x7f) == 0 {
        (*ret).exit_code = (status & 0xff00) >> 8;
    } else if (status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 {
        (*ret).signal = status & 0x7f;
    }
    core::mem::forget(_result);
}

/// Result of running a child process to completion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubprocessResult {
    /// True if the child was started at all.
    pub started: bool,
    /// True if the child was killed because it exceeded the timeout.
    pub timed_out: bool,
    /// Exit code if the child exited normally, otherwise -1.
    pub exit_code: i32,
    /// Terminating signal if the child was killed by one, otherwise 0.
    pub signal: i32,
    pub stdout_data: basic_string<i8>,
    pub stderr_data: basic_string<i8>,
    pub elapsed_us: usize,
    /// Why `started` is false.
    pub error: basic_string<i8>,
}

impl rt::Destroy for SubprocessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubprocessResult) { SubprocessResult::dtor(this) }
}

impl SubprocessResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).started = false;
        (*this).timed_out = false;
        (*this).exit_code = -1;
        (*this).signal = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).stdout_data);
        <basic_string<i8>>::ctor(&raw mut (*this).stderr_data);
        (*this).elapsed_us = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stderr_data);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stdout_data);
    }
}

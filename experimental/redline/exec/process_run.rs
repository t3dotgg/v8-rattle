// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/process_run.cc, experimental/redline/exec/process_run.h

use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_const_string};
use crate::lib::__vector::vector::{vector_i8_ptr, vector_pair_string_string, vector_string};
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

/// `args` without argv[0]; `env` is the complete environment of the child.
pub unsafe fn RunProcess(
    ret: *mut ProcessResult,
    executable: *const basic_string<i8>,
    args: *const vector_string,
    env: *const vector_pair_string_string,
    timeout_us: usize,
    max_stderr: usize,
) {
    ProcessResult::ctor(ret);
    let _result = rt::guard(ret);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(&raw mut err_pipe as *mut i32, 0o2000000) != 0 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"pipe2: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                strerror(*__errno_location()),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).error, t_1.live());
        }
        core::mem::forget(_result);
        return;
    }
    let mut argv_storage = vector_string::new();
    let _argv_storage = rt::guard(&raw mut argv_storage);
    vector_string::__Cr_reserve_usize_4df19(&raw mut argv_storage, vector_string::size(args).wrapping_add(1));
    vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv_storage, executable);
    vector_string::insert___wrap_iter_const_string_ptr_0(
        &raw mut argv_storage,
        __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(&raw mut argv_storage)),
        vector_string::begin_const(args),
        vector_string::end_const(args),
    );
    let mut argv = vector_i8_ptr::new();
    let _argv = rt::guard(&raw mut argv);
    vector_i8_ptr::__Cr_reserve_usize_4df19(
        &raw mut argv,
        vector_string::size(&raw const argv_storage).wrapping_add(1),
    );
    for s in rt::each(vector_string::begin(&raw mut argv_storage).__i_, vector_string::end(&raw mut argv_storage).__i_)
    {
        vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut argv, <basic_string<i8>>::__Cr_data_2ff9e(s));
    }
    vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut argv, std::ptr::null_mut::<i8>());
    let mut env_storage = vector_string::new();
    let _env_storage = rt::guard(&raw mut env_storage);
    vector_string::__Cr_reserve_usize_4df19(&raw mut env_storage, vector_pair_string_string::size(env));
    let mut begin_2 = vector_pair_string_string::begin_const(env);
    let end_2 = vector_pair_string_string::end_const(env);
    while !__Cr_op_eq_T_T_1f82b::<pair_const_string_const_string>(begin_2, end_2) {
        {
            let parts = begin_2.op_deref();
            let key = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
            let value = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
            rt::local!(entry, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(entry, key);
            let _entry = rt::guard(entry);
            <basic_string<i8>>::op_add_assign(entry, b'=' as i8);
            <basic_string<i8>>::op_add_assign_string_ref(entry, value);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut env_storage, entry);
        }
        __wrap_iter::<*const pair_const_string_const_string>::__Cr_op_inc_9f5ff(&raw mut begin_2);
    }
    let mut envp = vector_i8_ptr::new();
    let _envp = rt::guard(&raw mut envp);
    vector_i8_ptr::__Cr_reserve_usize_4df19(&raw mut envp, vector_string::size(&raw const env_storage).wrapping_add(1));
    for s in rt::each(vector_string::begin(&raw mut env_storage).__i_, vector_string::end(&raw mut env_storage).__i_) {
        vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut envp, <basic_string<i8>>::__Cr_data_2ff9e(s));
    }
    vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut envp, std::ptr::null_mut::<i8>());
    rt::local!(actions, posix_spawn_file_actions_t);
    posix_spawn_file_actions_init(actions);
    posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_addopen(actions, 1, c"/dev/null".as_ptr(), 1, 0);
    posix_spawn_file_actions_adddup2(actions, err_pipe[1], 2);
    rt::local!(attr, posix_spawnattr_t);
    posix_spawnattr_init(attr);
    rt::local!(empty_set, __sigset_t);
    sigemptyset(empty_set);
    posix_spawnattr_setsigmask(attr, empty_set);
    rt::local!(default_set, __sigset_t);
    sigfillset(default_set);
    posix_spawnattr_setsigdefault(attr, default_set);
    posix_spawnattr_setpgroup(attr, 0);
    posix_spawnattr_setflags(attr, 8 | 4 | 2);
    let mut pid: i32 = 0;
    let clock = Stopwatch::new();
    let rc = posix_spawn(
        &raw mut pid,
        <basic_string<i8>>::__Cr_c_str_const_e0295(executable),
        actions,
        attr,
        vector_i8_ptr::data(&raw mut argv),
        vector_i8_ptr::data(&raw mut envp),
    );
    posix_spawn_file_actions_destroy(actions);
    posix_spawnattr_destroy(attr);
    close(err_pipe[1]);
    if rc != 0 {
        close(err_pipe[0]);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_3.p(),
                {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"posix_spawn: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                strerror(rc),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).error, t_3.live());
        }
        core::mem::forget(_result);
        return;
    }
    let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>());
    (*ret).started = true;
    // Read stderr until EOF or the timeout; keep at most max_stderr bytes.
    rt::local!(buffer, [i8; 8192]);
    let mut open = true;
    while open {
        let elapsed = Stopwatch::ElapsedUs(&raw const clock);
        if elapsed >= timeout_us {
            (*ret).timed_out = true;
            kill(pid.wrapping_neg(), 9);
            kill(pid, 9);
            break;
        }
        let left_ms = timeout_us.wrapping_sub(elapsed).wrapping_add(999) / 1000;
        let mut pfd = pollfd { fd: err_pipe[0], events: 1, revents: 0 };
        let ready = poll(&raw mut pfd, 1, left_ms.min(1000) as i32);
        if ready < 0 && *__errno_location() != 4 {
            break;
        }
        if ready <= 0 {
            continue;
        }
        let n = read(err_pipe[0], buffer as *mut rt::c_void, size_of::<[i8; 8192]>());
        if n > 0 {
            let room = max_stderr
                .wrapping_sub(max_stderr.min(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*ret).stderr_text)));
            <basic_string<i8>>::append_i8_ptr_usize(
                &raw mut (*ret).stderr_text,
                buffer as *const i8,
                room.min(n as usize),
            );
        } else if n == 0 || *__errno_location() != 4 {
            open = false;
        }
    }
    close(err_pipe[0]);
    let mut status: i32 = 0;
    while waitpid(pid, &raw mut status, 0) < 0 && *__errno_location() == 4 {}
    (*ret).wall_us = Stopwatch::ElapsedUs(&raw const clock);
    if (status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 {
        (*ret).signal = status & 0x7f;
    } else if (status & 0x7f) == 0 {
        (*ret).exit_code = (status & 0xff00) >> 8;
    }
    core::mem::forget(_result);
}

// Runs a program once as a plain process (no REPRL): stdout goes to
// /dev/null, stderr is captured (bounded), and the process is killed after a
// timeout. The crash amplifier uses it to measure a d8 command line exactly as
// ClusterFuzz runs it.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessResult {
    /// false: the process could not be spawned
    pub started: bool,
    /// valid if signal == 0
    pub exit_code: i32,
    /// the signal that ended the process, or 0
    pub signal: i32,
    /// killed after the timeout
    pub timed_out: bool,
    pub wall_us: usize,
    /// at most max_stderr bytes
    pub stderr_text: basic_string<i8>,
    /// why it could not be spawned
    pub error: basic_string<i8>,
}

impl rt::Destroy for ProcessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessResult) { ProcessResult::dtor(this) }
}

impl ProcessResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).started = false;
        (*this).exit_code = 0;
        (*this).signal = 0;
        (*this).timed_out = false;
        (*this).wall_us = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).stderr_text);
        <basic_string<i8>>::ctor(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stderr_text);
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/reprl.cc, experimental/redline/exec/reprl.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::MonotonicNowUs;
use crate::experimental::redline::copies::lib::__mutex::once_flag::__Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_98632;
use crate::experimental::redline::exec::execution::{Execution, outcome};
use crate::imports::{
    __errno_location, access, close, dup3, fcntl_c695b, ftruncate, kill, lseek, memfd_create, mmap, munmap,
    open64_a3272, pipe2, posix_spawn, posix_spawn_file_actions_adddup2, posix_spawn_file_actions_addopen,
    posix_spawn_file_actions_destroy, posix_spawn_file_actions_init, posix_spawnattr_destroy, posix_spawnattr_init,
    posix_spawnattr_setflags, posix_spawnattr_setpgroup, posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask,
    prlimit, sigaddset, sigemptyset, strerror, usleep, waitpid, write,
};
use crate::lib::__functional::function::__Cr_function_703b7;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{unique_ptr_DataChannel, unique_ptr_ReprlChild};
use crate::lib::__mutex::once_flag::once_flag;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_const_string};
use crate::lib::__vector::vector::{vector_i8_ptr, vector_pair_string_string, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

/// Well-known file descriptor numbers on the child side.
pub const kChildCtrlIn: i32 = 100;

pub const kChildCtrlOut: i32 = 101;

pub const kChildDataIn: i32 = 102;

pub const kChildDataOut: i32 = 103;

/// Maximum size of a data channel (and thus of a script / of captured
/// output). Same value as Fuzzilli's REPRL_MAX_DATA_SIZE.
pub const kMaxDataSize: usize = 16 << 20;

/// poll(2) takes an int number of milliseconds.
pub const kMaxTimeoutUs: usize = 2147483647 * 1000;

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"reprl".as_ptr());

pub unsafe fn Errno(ret: *mut basic_string<i8>, what: *const i8) {
    StringPrintf(ret, c"%s: %s".as_ptr(), rt::va!(what, strerror(*__errno_location())));
}

pub unsafe fn ReadExact(fd: i32, dst: *mut rt::c_void, len: usize) -> bool {
    let mut p = dst as *mut u8;
    let mut remaining = len;
    while remaining > 0 {
        let n = read(fd, p as *mut rt::c_void, remaining);
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        if n == 0 {
            return false;
        }
        p = p.offset(n);
        remaining = remaining.wrapping_sub(n as usize);
    }
    true
}

pub unsafe fn WriteExact(fd: i32, src: *const rt::c_void, len: usize) -> bool {
    let mut p = src as *const u8;
    let mut remaining = len;
    while remaining > 0 {
        let n = write(fd, p as *const rt::c_void, remaining);
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        p = p.offset(n);
        remaining = remaining.wrapping_sub(n as usize);
    }
    true
}

/// Reserves the well-known fds once per process so that no other descriptor
/// of ours can collide with them (which would break the dup2 dance during
/// spawning), and ignores SIGPIPE since we may write to a pipe whose child
/// has already died.
pub unsafe fn InitializeProcessOnce() {
    __Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_98632(
        InitializeProcessOnce_once.p(),
        &mut InitializeProcessOnce_Lambda { _empty: 0 },
    );
}

pub static InitializeProcessOnce_once: rt::Global<once_flag> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeProcessOnce_Lambda {
    pub _empty: u8,
}

impl InitializeProcessOnce_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let devnull = open64_a3272(c"/dev/null".as_ptr(), 2 | 0o2000000);
        if devnull >= 0 {
            {
                let mut t_1 = rt::room!([i32; 4]);
                *(&raw mut t_1 as *mut i32) = kChildCtrlIn;
                *(&raw mut t_1 as *mut i32).add(1) = kChildCtrlOut;
                *(&raw mut t_1 as *mut i32).add(2) = kChildDataIn;
                *(&raw mut t_1 as *mut i32).add(3) = kChildDataOut;
                let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 4 };
                for fd in rt::values(range_1.begin(), range_1.end()) {
                    dup3(devnull, fd, 0o2000000);
                }
            }
            close(devnull);
        }
        rt::signal(13i32, rt::fn_from_address::<Option<unsafe fn(i32)>>(1));
    }
}

/// A unidirectional channel for larger amounts of data, implemented as a
/// RAM-backed file whose descriptor is shared with the child and which is
/// mapped into our address space. Because the child's descriptor is a dup of
/// ours, both share the file offset: the child simply read(2)s / write(2)s
/// and we learn how much it wrote from lseek(SEEK_CUR).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataChannel {
    pub fd_: i32,
    pub mapping_: *mut i8,
}

impl DataChannel {
    #[inline]
    pub unsafe fn Create(name: *const i8, error: *mut basic_string<i8>) -> unique_ptr_DataChannel {
        let fd = memfd_create(name, 1 | 2);
        if fd < 0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                Errno(t_1.p(), c"memfd_create".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return unique_ptr_DataChannel::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if ftruncate(fd, kMaxDataSize as isize) != 0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                Errno(t_2.p(), c"ftruncate".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            close(fd);
            return unique_ptr_DataChannel::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Seal the size of the file to the size of our mapping. A child cannot
        // shrink the file, which would make the mapping fault with SIGBUS. A child
        // also cannot grow it: a write past the end fails with EPERM. Thus each
        // channel uses at most kMaxDataSize of memory.
        if fcntl_c695b(fd, 1033, 2 | 4) != 0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                Errno(t_3.p(), c"fcntl(F_ADD_SEALS)".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            close(fd);
            return unique_ptr_DataChannel::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mapping = mmap(std::ptr::null_mut::<rt::c_void>(), kMaxDataSize, 1 | 2, 1, fd, 0);
        if mapping == usize::MAX as *mut rt::c_void {
            {
                rt::temp!(t_4, basic_string<i8>);
                Errno(t_4.p(), c"mmap".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
            }
            close(fd);
            return unique_ptr_DataChannel::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_DataChannel::new_165(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(fd, mapping as *mut i8),
        ))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        munmap((*this).mapping_ as *mut rt::c_void, kMaxDataSize);
        close((*this).fd_);
    }

    #[inline]
    pub unsafe fn fd(this: *const Self) -> i32 { (*this).fd_ }

    #[inline]
    pub unsafe fn mapping(this: *mut Self) -> *mut i8 { (*this).mapping_ }

    #[inline]
    pub unsafe fn Rewind(this: *mut Self) { lseek((*this).fd_, 0, 0); }

    #[inline]
    pub unsafe fn Content(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        let mut pos = lseek((*this).fd_, 0, 1);
        if pos < 0 {
            pos = 0;
        }
        let size = (pos as usize).min(kMaxDataSize);
        basic_string_view::<i8, char_traits_i8>::new_T((*this).mapping_, size)
    }

    #[inline]
    pub unsafe fn new(fd: i32, mapping: *mut i8) -> Self { Self { fd_: fd, mapping_: mapping } }
}

impl ReprlChild {
    pub unsafe fn Create(options: *mut ReprlChild_Options, error: *mut basic_string<i8>) -> unique_ptr_ReprlChild {
        InitializeProcessOnce();
        let mut child: unique_ptr_ReprlChild = {
            rt::temp!(t_2, ReprlChild_Options);
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            ReprlChild_Options::ctor_Options_ref(t_2.p(), options);
            Self::ctor(p_1, t_2.live());
            unique_ptr_ReprlChild::new_165(p_1)
        };
        let _child = rt::guard(&raw mut child);
        if !Self::Initialize(child.op_arrow(), error) {
            return unique_ptr_ReprlChild::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_ReprlChild::new(&raw mut child)
    }

    pub unsafe fn ctor(this: *mut Self, options: *mut ReprlChild_Options) {
        ReprlChild_Options::ctor_Options_ref(&raw mut (*this).options_, options);
        (*this).argv_storage_ = vector_string::new();
        (*this).env_storage_ = vector_string::new();
        (*this).argv_ = vector_i8_ptr::new();
        (*this).envp_ = vector_i8_ptr::new();
        (*this).random_args_ = vector_string::new();
        (*this).pinned_ = false;
        (*this).script_channel_ = unique_ptr_DataChannel::new_157();
        (*this).fuzzout_channel_ = unique_ptr_DataChannel::new_157();
        (*this).stdout_channel_ = unique_ptr_DataChannel::new_157();
        (*this).stderr_channel_ = unique_ptr_DataChannel::new_157();
        (*this).pid_ = 0;
        (*this).ctrl_in_ = -1;
        (*this).ctrl_out_ = -1;
        (*this).execs_since_spawn_ = 0;
        (*this).execs_since_draw_ = 0;
        (*this).total_spawns_ = 0;
        (*this).total_executions_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::Kill(this);
        unique_ptr_DataChannel::__Cr_dtor_3663a(&raw mut (*this).stderr_channel_);
        unique_ptr_DataChannel::__Cr_dtor_3663a(&raw mut (*this).stdout_channel_);
        unique_ptr_DataChannel::__Cr_dtor_3663a(&raw mut (*this).fuzzout_channel_);
        unique_ptr_DataChannel::__Cr_dtor_3663a(&raw mut (*this).script_channel_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).random_args_);
        vector_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).envp_);
        vector_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).argv_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).env_storage_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).argv_storage_);
        ReprlChild_Options::dtor(&raw mut (*this).options_);
    }

    pub unsafe fn Initialize(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.executable) {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"No target executable given".as_ptr());
            return false;
        }
        if access(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.executable), 1) != 0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"Target executable %s is not executable: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.executable),
                        strerror(*__errno_location())
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        Self::BuildArgv(this);
        let mut begin_1 = vector_pair_string_string::begin(&raw mut (*this).options_.env);
        let end_1 = vector_pair_string_string::end(&raw mut (*this).options_.env);
        while !__Cr_op_eq_T_T_bc68b::<pair_const_string_const_string>(begin_1, end_1) {
            {
                let parts = begin_1.op_deref() as *const pair_const_string_const_string;
                let key = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
                let value = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
                rt::local!(entry, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(entry, key);
                let _entry = rt::guard(entry);
                <basic_string<i8>>::op_add_assign(entry, b'=' as i8);
                <basic_string<i8>>::op_add_assign_string_ref(entry, value);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).env_storage_, entry);
            }
            __wrap_iter::<*mut pair_const_string_const_string>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        for s in rt::each(
            vector_string::begin(&raw mut (*this).env_storage_).__i_,
            vector_string::end(&raw mut (*this).env_storage_).__i_,
        ) {
            vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut (*this).envp_, <basic_string<i8>>::__Cr_data_2ff9e(s));
        }
        vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut (*this).envp_, std::ptr::null_mut::<i8>());
        unique_ptr_DataChannel::op_assign_unique_ptr_DataChannel_ref(
            &raw mut (*this).script_channel_,
            &mut rt::scoped(DataChannel::Create(c"redline_reprl_script".as_ptr(), error)).0,
        );
        if !(*this).script_channel_.to_bool() {
            return false;
        }
        unique_ptr_DataChannel::op_assign_unique_ptr_DataChannel_ref(
            &raw mut (*this).fuzzout_channel_,
            &mut rt::scoped(DataChannel::Create(c"redline_reprl_fuzzout".as_ptr(), error)).0,
        );
        if !(*this).fuzzout_channel_.to_bool() {
            return false;
        }
        if (*this).options_.capture_stdout {
            unique_ptr_DataChannel::op_assign_unique_ptr_DataChannel_ref(
                &raw mut (*this).stdout_channel_,
                &mut rt::scoped(DataChannel::Create(c"redline_reprl_stdout".as_ptr(), error)).0,
            );
            if !(*this).stdout_channel_.to_bool() {
                return false;
            }
        }
        if (*this).options_.capture_stderr {
            unique_ptr_DataChannel::op_assign_unique_ptr_DataChannel_ref(
                &raw mut (*this).stderr_channel_,
                &mut rt::scoped(DataChannel::Create(c"redline_reprl_stderr".as_ptr(), error)).0,
            );
            if !(*this).stderr_channel_.to_bool() {
                return false;
            }
        }
        true
    }

    pub unsafe fn OnChildTerminated(this: *mut Self) {
        if (*this).pid_ == 0 {
            return;
        }
        (*this).pid_ = 0;
        close((*this).ctrl_in_);
        close((*this).ctrl_out_);
        (*this).ctrl_out_ = -1;
        (*this).ctrl_in_ = -1;
    }

    /// Terminates the current child, if any.
    pub unsafe fn Kill(this: *mut Self) {
        if (*this).pid_ == 0 {
            return;
        }
        kill((*this).pid_.wrapping_neg(), 9);
        kill((*this).pid_, 9);
        let mut status: i32 = 0;
        while waitpid((*this).pid_, &raw mut status, 0) < 0 && *__errno_location() == 4 {}
        Self::OnChildTerminated(this);
    }

    /// Builds argv_ from the executable, random_args_ and the options.
    pub unsafe fn BuildArgv(this: *mut Self) {
        vector_string::__Cr_clear_1091c(&raw mut (*this).argv_storage_);
        vector_i8_ptr::__Cr_clear_b473f(&raw mut (*this).argv_);
        vector_string::__Cr_push_back_string_ref_ccded(
            &raw mut (*this).argv_storage_,
            &raw const (*this).options_.executable,
        );
        {
            rt::local!(range_1, vector_string);
            Self::CurrentArgs(range_1, this);
            let _range_1 = rt::guard(range_1);
            for arg in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*this).argv_storage_, arg);
            }
        }
        for s in rt::each(
            vector_string::begin(&raw mut (*this).argv_storage_).__i_,
            vector_string::end(&raw mut (*this).argv_storage_).__i_,
        ) {
            vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut (*this).argv_, <basic_string<i8>>::__Cr_data_2ff9e(s));
        }
        vector_i8_ptr::__Cr_push_back_T_780bf(&raw mut (*this).argv_, std::ptr::null_mut::<i8>());
    }

    pub unsafe fn CurrentArgs(ret: *mut vector_string, this: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, &raw const (*this).random_args_);
        let _args = rt::guard(ret);
        vector_string::insert___wrap_iter_const_string_ptr_0(
            ret,
            __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(ret)),
            vector_string::begin_const(&raw const (*this).options_.args),
            vector_string::end_const(&raw const (*this).options_.args),
        );
        core::mem::forget(_args);
    }

    /// Keeps the random flags of the current child for the next children,
    /// until Pin(false). Most executions run pinned (the reruns and the
    /// minimizer), so most respawns happen there. Thus Pin(false) kills the
    /// child if its flags ran max_execs_before_respawn executions.
    pub unsafe fn Pin(this: *mut Self, pinned: bool) {
        (*this).pinned_ = pinned;
        // The respawns while pinned kept the flags. Replace a child whose flags
        // are as old as the respawn limit: the next child draws new flags.
        if !pinned
            && <__Cr_function_703b7<*mut vector_string>>::to_bool(&raw const (*this).options_.random_args)
            && (*this).options_.max_execs_before_respawn > 0
            && (*this).execs_since_draw_ >= (*this).options_.max_execs_before_respawn
        {
            Self::Kill(this);
        }
    }

    pub unsafe fn Spawn(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        // A new child gets new random flags, unless they are pinned. The first
        // child always gets them.
        if <__Cr_function_703b7<*mut vector_string>>::to_bool(&raw const (*this).options_.random_args)
            && (!(*this).pinned_ || (*this).total_spawns_ == 0)
        {
            {
                rt::temp!(t_1, vector_string);
                <__Cr_function_703b7<*mut vector_string>>::__Cr_call_const_05d61(
                    t_1.p(),
                    &raw const (*this).options_.random_args,
                );
                vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).random_args_, t_1.live());
            }
            (*this).execs_since_draw_ = 0;
            Self::BuildArgv(this);
        }
        let mut child_to_parent: [i32; 2] = [-1, -1];
        let mut parent_to_child: [i32; 2] = [-1, -1];
        if pipe2(&raw mut child_to_parent as *mut i32, 0o2000000) != 0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                Errno(t_2.p(), c"pipe2".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
        if pipe2(&raw mut parent_to_child as *mut i32, 0o2000000) != 0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                Errno(t_3.p(), c"pipe2".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            close(child_to_parent[0]);
            close(child_to_parent[1]);
            return false;
        }
        // posix_spawn uses vfork semantics on Linux, which is what makes
        // respawning cheap. All descriptors we own are O_CLOEXEC, so only the
        // explicitly dup2'ed ones survive the exec.
        rt::local!(actions, posix_spawn_file_actions_t);
        posix_spawn_file_actions_init(actions);
        posix_spawn_file_actions_adddup2(actions, parent_to_child[0], kChildCtrlIn);
        posix_spawn_file_actions_adddup2(actions, child_to_parent[1], kChildCtrlOut);
        posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).script_channel_.op_arrow()), kChildDataIn);
        posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).fuzzout_channel_.op_arrow()), kChildDataOut);
        posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
        if (*this).stdout_channel_.to_bool() {
            posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).stdout_channel_.op_arrow()), 1);
        } else {
            posix_spawn_file_actions_addopen(actions, 1, c"/dev/null".as_ptr(), 1, 0);
        }
        if (*this).stderr_channel_.to_bool() {
            posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).stderr_channel_.op_arrow()), 2);
        } else {
            posix_spawn_file_actions_addopen(actions, 2, c"/dev/null".as_ptr(), 1, 0);
        }
        rt::local!(attr, posix_spawnattr_t);
        posix_spawnattr_init(attr);
        // Start the child with a clean signal mask and default dispositions
        // (we ignore SIGPIPE ourselves, the child should not inherit that).
        rt::local!(empty_set, __sigset_t);
        sigemptyset(empty_set);
        posix_spawnattr_setsigmask(attr, empty_set);
        rt::local!(default_set, __sigset_t);
        sigemptyset(default_set);
        sigaddset(default_set, 13);
        posix_spawnattr_setsigdefault(attr, default_set);
        posix_spawnattr_setpgroup(attr, 0);
        posix_spawnattr_setflags(attr, 8 | 4 | 2);
        let mut pid: i32 = 0;
        let rc = posix_spawn(
            &raw mut pid,
            *vector_i8_ptr::op_index(&raw mut (*this).argv_, 0),
            actions,
            attr,
            vector_i8_ptr::data(&raw mut (*this).argv_),
            vector_i8_ptr::data(&raw mut (*this).envp_),
        );
        posix_spawn_file_actions_destroy(actions);
        posix_spawnattr_destroy(attr);
        close(child_to_parent[1]);
        close(parent_to_child[0]);
        if rc != 0 {
            close(child_to_parent[0]);
            close(parent_to_child[1]);
            {
                rt::temp!(t_4, basic_string<i8>);
                StringPrintf(
                    t_4.p(),
                    c"posix_spawn(%s) failed: %s".as_ptr(),
                    rt::va!(*vector_i8_ptr::op_index(&raw mut (*this).argv_, 0), strerror(rc)),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
            }
            return false;
        }
        (*this).pid_ = pid;
        (*this).ctrl_in_ = child_to_parent[0];
        (*this).ctrl_out_ = parent_to_child[1];
        (*this).execs_since_spawn_ = 0;
        (*this).total_spawns_ = (*this).total_spawns_.wrapping_add(1);
        // No core dumps from the target: with crashes being the point of the
        // exercise they would fill the disk. Doing this from the parent keeps
        // core dumps enabled for redline itself.
        let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit((*this).pid_, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>()) != 0 {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"prlimit(RLIMIT_CORE) failed: %s".as_ptr(),
                rt::va!(strerror(*__errno_location())),
            );
        }
        // HELO handshake.
        let startup_deadline = MonotonicNowUs().wrapping_add((*this).options_.startup_timeout_us);
        let mut res: i32 = 0;
        loop {
            let now = MonotonicNowUs();
            let remaining_ms: i32 = if now >= startup_deadline {
                0
            } else {
                (startup_deadline.wrapping_sub(now).wrapping_add(999) / 1000).min(2147483647) as i32
            };
            let mut pfd = pollfd { fd: (*this).ctrl_in_, events: 1, revents: 0 };
            res = poll(&raw mut pfd, 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        let mut helo: [i8; 4] = [0, 0, 0, 0];
        if res != 1 || !ReadExact((*this).ctrl_in_, &raw mut helo as *mut rt::c_void, 4) {
            rt::local!(output, basic_string<i8>);
            <basic_string<i8>>::ctor(output);
            let _output = rt::guard(output);
            if (*this).stderr_channel_.to_bool() {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(
                        t_5.p(),
                        DataChannel::Content((*this).stderr_channel_.op_arrow()),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(output, t_5.live());
                }
            }
            Self::Kill(this);
            {
                rt::temp!(t_6, basic_string<i8>);
                StringPrintf(
                    t_6.p(),
                    c"Did not receive HELO from target %s (%s). Is it built with v8_redline=true? stderr: %s".as_ptr(),
                    rt::va!(
                        *vector_i8_ptr::op_index(&raw mut (*this).argv_, 0),
                        if res == 0 { c"timeout".as_ptr() } else { c"child exited".as_ptr() },
                        <basic_string<i8>>::__Cr_c_str_const_e0295(output)
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_6.live());
            }
            return false;
        }
        if rt::memcmp(&raw mut helo as *const rt::c_void, c"HELO".as_ptr() as *const rt::c_void, 4usize) != 0 {
            Self::Kill(this);
            <basic_string<i8>>::op_assign_i8_ptr(error, c"Received invalid HELO message from target".as_ptr());
            return false;
        }
        if !WriteExact((*this).ctrl_out_, c"HELO".as_ptr() as *const rt::c_void, 4) {
            Self::Kill(this);
            {
                rt::temp!(t_7, basic_string<i8>);
                Errno(t_7.p(), c"Failed to send HELO reply".as_ptr());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_7.live());
            }
            return false;
        }
        // Detect targets that re-enable core dumps themselves.
        let mut core_limit = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit((*this).pid_, RLIMIT_CORE, std::ptr::null::<rlimit>(), &raw mut core_limit) == 0
            && (core_limit.rlim_cur != 0 || core_limit.rlim_max != 0)
        {
            Self::Kill(this);
            <basic_string<i8>>::op_assign_i8_ptr(error, c"Target raised RLIMIT_CORE; refusing to fuzz it".as_ptr());
            return false;
        }
        true
    }

    pub unsafe fn CollectOutput(this: *mut Self, result: *mut Execution) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(
                t_1.p(),
                DataChannel::Content((*this).fuzzout_channel_.op_arrow()),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*result).fuzzout, t_1.live());
        }
        if (*this).stdout_channel_.to_bool() {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(
                    t_2.p(),
                    DataChannel::Content((*this).stdout_channel_.op_arrow()),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*result).stdout_output, t_2.live());
            }
        }
        if (*this).stderr_channel_.to_bool() {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(
                    t_3.p(),
                    DataChannel::Content((*this).stderr_channel_.op_arrow()),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*result).stderr_output, t_3.live());
            }
        }
    }

    /// Executes `script`, spawning a child first if none is running. Returns
    /// true if the execution happened (whatever its outcome). Returns false
    /// on an infrastructure failure (cannot spawn, protocol violation) with a
    /// description in *error; the child, if any, has been killed in that case
    /// and the next call will spawn a fresh one.
    pub unsafe fn Execute(
        this: *mut Self,
        script: basic_string_view<i8, char_traits_i8>,
        timeout_us: usize,
        result: *mut Execution,
        error: *mut basic_string<i8>,
    ) -> bool {
        {
            rt::temp!(t_1, Execution);
            Execution::ctor(t_1.p());
            Execution::op_assign(result, t_1.live());
        }
        if script.size() > kMaxDataSize {
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(t_2.p(), c"Script too large (%zu bytes)".as_ptr(), rt::va!(script.size()));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
        if timeout_us > kMaxTimeoutUs {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"Timeout too large".as_ptr());
            return false;
        }
        if (*this).pid_ != 0
            && (*this).options_.max_execs_before_respawn > 0
            && (*this).execs_since_spawn_ >= (*this).options_.max_execs_before_respawn
        {
            Self::Kill(this);
        }
        // Reset the file positions so the child can simply read(2) and write(2).
        DataChannel::Rewind((*this).script_channel_.op_arrow());
        DataChannel::Rewind((*this).fuzzout_channel_.op_arrow());
        if (*this).stdout_channel_.to_bool() {
            DataChannel::Rewind((*this).stdout_channel_.op_arrow());
        }
        if (*this).stderr_channel_.to_bool() {
            DataChannel::Rewind((*this).stderr_channel_.op_arrow());
        }
        if (*this).pid_ == 0 && !Self::Spawn(this, error) {
            return false;
        }
        memcpy(
            DataChannel::mapping((*this).script_channel_.op_arrow()) as *mut rt::c_void,
            script.data() as *const rt::c_void,
            script.size(),
        );
        let mut script_size = script.size();
        if !WriteExact((*this).ctrl_out_, c"exec".as_ptr() as *const rt::c_void, 4)
            || !WriteExact((*this).ctrl_out_, &raw mut script_size as *const rt::c_void, 8)
        {
            // The child may have died between executions.
            let mut status: i32 = 0;
            if waitpid((*this).pid_, &raw mut status, 1) == (*this).pid_ {
                Self::OnChildTerminated(this);
                if (status & 0x7f) == 0 {
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        StringPrintf(
                            t_3.p(),
                            c"Child unexpectedly exited with status %d between executions".as_ptr(),
                            rt::va!((status & 0xff00) >> 8),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
                    }
                } else {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        StringPrintf(
                            t_4.p(),
                            c"Child unexpectedly terminated with signal %d between executions".as_ptr(),
                            rt::va!(status & 0x7f),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
                    }
                }
                return false;
            }
            rt::local!(message, basic_string<i8>);
            Errno(message, c"Failed to send command to child".as_ptr());
            let _message = rt::guard(message);
            Self::Kill(this);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, message);
            return false;
        }
        (*this).total_executions_ = (*this).total_executions_.wrapping_add(1);
        (*this).execs_since_spawn_ = (*this).execs_since_spawn_.wrapping_add(1);
        (*this).execs_since_draw_ = (*this).execs_since_draw_.wrapping_add(1);
        // Wait for the status word, EOF (child died) or the timeout.
        let start = MonotonicNowUs();
        let deadline = start.wrapping_add(timeout_us);
        let mut res: i32 = 0;
        loop {
            let now = MonotonicNowUs();
            let remaining_ms: i32 = if now >= deadline {
                0
            } else {
                (deadline.wrapping_sub(now).wrapping_add(999) / 1000).min(2147483647) as i32
            };
            let mut pfd = pollfd { fd: (*this).ctrl_in_, events: 1, revents: 0 };
            res = poll(&raw mut pfd, 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        (*result).exec_time_us = MonotonicNowUs().wrapping_sub(start);
        if res == 0 {
            Self::Kill(this);
            (*result).outcome = outcome::kTimedOut;
            Self::CollectOutput(this, result);
            return true;
        }
        if res < 0 {
            rt::local!(message, basic_string<i8>);
            Errno(message, c"poll".as_ptr());
            let _message_2 = rt::guard(message);
            Self::Kill(this);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, message);
            return false;
        }
        let mut status: i32 = 0;
        let mut rv: isize = 0;
        loop {
            rv = read((*this).ctrl_in_, &raw mut status as *mut rt::c_void, 4);
            if !(rv < 0 && *__errno_location() == 4) {
                break;
            }
        }
        if rv < 0 {
            rt::local!(message, basic_string<i8>);
            Errno(message, c"Failed to read from control pipe".as_ptr());
            let _message_3 = rt::guard(message);
            Self::Kill(this);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, message);
            return false;
        }
        if rv != 4 {
            // EOF: most likely the child crashed. Reap it; waitpid may not succeed
            // immediately after the pipe closed, so retry briefly.
            let mut wait_status: i32 = 0;
            let mut reaped = false;
            let wait_deadline = MonotonicNowUs().wrapping_add(timeout_us.max(1000000));
            while MonotonicNowUs() < wait_deadline {
                let r = waitpid((*this).pid_, &raw mut wait_status, 1);
                if r == (*this).pid_ {
                    reaped = true;
                    break;
                }
                if r < 0 && *__errno_location() != 4 {
                    break;
                }
                usleep(10);
            }
            if !reaped {
                Self::Kill(this);
                <basic_string<i8>>::op_assign_i8_ptr(error, c"Child in unexpected state after execution".as_ptr());
                return false;
            }
            Self::OnChildTerminated(this);
            if (wait_status & 0x7f) == 0 {
                status = ((wait_status & 0xff00) >> 8) << 8;
            } else if (wait_status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 {
                status = wait_status & 0x7f;
            } else {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    StringPrintf(t_5.p(), c"waitpid returned unexpected child state %d".as_ptr(), rt::va!(wait_status));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_5.live());
                }
                return false;
            }
        }
        if status < 0 {
            Self::Kill(this);
            {
                rt::temp!(t_6, basic_string<i8>);
                StringPrintf(t_6.p(), c"Child reported invalid status %d".as_ptr(), rt::va!(status));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_6.live());
            }
            return false;
        }
        status &= 0xffff;
        let signal_number = status & 0xff;
        let exit_code = (status >> 8) & 0xff;
        if signal_number != 0 {
            (*result).outcome = outcome::kCrashed;
            (*result).signal = signal_number;
            // A child that reported a signal in-band cannot be trusted anymore.
            if (*this).pid_ != 0 {
                Self::Kill(this);
            }
        } else {
            (*result).exit_code = exit_code;
            (*result).outcome = if exit_code == 0 { outcome::kSucceeded } else { outcome::kFailed };
        }
        Self::CollectOutput(this, result);
        true
    }
}

/// Drives one target process over the REPRL ("read-eval-print-reset-loop")
/// protocol implemented by d8 when built with v8_redline=true. This is a C++
/// port of Fuzzilli's libreprl and speaks exactly the same protocol:
///
///  - The child is started with four well-known file descriptors:
///      100: control pipe, child reads commands ("exec" + 8 byte script size)
///      101: control pipe, child writes a 4 byte status word per execution
///      102: data channel, child reads the script source
///      103: data channel, child writes redline('REDLINE_PRINT') output
///    plus an "SHM_ID" environment variable naming the coverage bitmap.
///  - After startup the child writes "HELO" on 101 and expects "HELO" on 100.
///  - Per execution the parent writes the script into the 102 channel, sends
///    "exec" and the size, waits for the status word (or a timeout, or EOF
///    which means the child died). The status word is `exit_code << 8`;
///    children that die report their wait status (signal in the low byte).
///  - The same child is reused for many executions; it is killed on timeouts,
///    crashes, and after max_execs_before_respawn executions.
///
/// Instances are not thread-safe: use one per worker thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReprlChild {
    pub options_: ReprlChild_Options,
    pub argv_storage_: vector_string,
    pub env_storage_: vector_string,
    pub argv_: vector_i8_ptr,
    pub envp_: vector_i8_ptr,
    pub random_args_: vector_string,
    pub pinned_: bool,
    /// parent -> child (fd 102)
    pub script_channel_: unique_ptr_DataChannel,
    /// child -> parent (fd 103)
    pub fuzzout_channel_: unique_ptr_DataChannel,
    pub stdout_channel_: unique_ptr_DataChannel,
    pub stderr_channel_: unique_ptr_DataChannel,
    pub pid_: i32,
    /// we read status words here
    pub ctrl_in_: i32,
    /// we write commands here
    pub ctrl_out_: i32,
    pub execs_since_spawn_: i32,
    pub execs_since_draw_: i32,
    pub total_spawns_: usize,
    pub total_executions_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReprlChild_Options {
    pub executable: basic_string<i8>,
    /// without argv[0]
    pub args: vector_string,
    /// Complete environment of the child (this class adds nothing itself).
    pub env: vector_pair_string_string,
    pub capture_stdout: bool,
    pub capture_stderr: bool,
    /// Kill and respawn the child after this many executions to bound the
    /// amount of state that accumulates in the target. 0 disables this.
    pub max_execs_before_respawn: i32,
    /// How long to wait for the HELO handshake after spawning.
    pub startup_timeout_us: usize,
    /// If set, each new child gets the flags that this function returns,
    /// before `args`, so that a flag in `args` wins. While the child is
    /// pinned (Pin()), a new child gets the flags of the last one instead.
    /// Pin(false) kills a child whose flags ran max_execs_before_respawn
    /// executions, so that the next child gets new flags.
    pub random_args: __Cr_function_703b7<*mut vector_string>,
}

impl rt::Destroy for ReprlChild_Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReprlChild_Options) { ReprlChild_Options::dtor(this) }
}

impl ReprlChild_Options {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).executable);
        (*this).args = vector_string::new();
        (*this).env = vector_pair_string_string::new();
        (*this).capture_stdout = true;
        (*this).capture_stderr = true;
        (*this).max_execs_before_respawn = 1000;
        (*this).startup_timeout_us = 60 * 1000 * 1000;
        (*this).random_args = <__Cr_function_703b7<*mut vector_string>>::__Cr_new_268cf();
    }

    #[inline]
    pub unsafe fn ctor_Options_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).executable, &raw mut (*p1).executable);
        (*this).args = vector_string::__Cr_new_T_8c437(&raw mut (*p1).args);
        (*this).env = vector_pair_string_string::__Cr_new_T_8c437(&raw mut (*p1).env);
        (*this).capture_stdout = (*p1).capture_stdout;
        (*this).capture_stderr = (*p1).capture_stderr;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).startup_timeout_us = (*p1).startup_timeout_us;
        (*this).random_args =
            <__Cr_function_703b7<*mut vector_string>>::__Cr_new_function_fn_ref_2f61b(&raw mut (*p1).random_args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <__Cr_function_703b7<*mut vector_string>>::__Cr_dtor_a99a7(&raw mut (*this).random_args);
        vector_pair_string_string::__Cr_dtor_5f2f3(&raw mut (*this).env);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).args);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).executable);
    }
}

impl ReprlChild {
    #[inline]
    pub unsafe fn is_running(this: *const Self) -> bool { (*this).pid_ != 0 }

    #[inline]
    pub unsafe fn pid(this: *const Self) -> i32 { (*this).pid_ }

    #[inline]
    pub unsafe fn execs_since_spawn(this: *const Self) -> i32 { (*this).execs_since_spawn_ }

    #[inline]
    pub unsafe fn total_spawns(this: *const Self) -> usize { (*this).total_spawns_ }

    #[inline]
    pub unsafe fn pinned(this: *const Self) -> bool { (*this).pinned_ }

    /// Executions since the last draw of random flags.
    #[inline]
    pub unsafe fn execs_since_draw(this: *const Self) -> i32 { (*this).execs_since_draw_ }

    /// The random flags of the current (or last) child, and all its flags.
    #[inline]
    pub unsafe fn random_args(this: *const Self) -> *const vector_string { &raw const (*this).random_args_ }
}

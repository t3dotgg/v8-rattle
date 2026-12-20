// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/subprocess.cc, third_party/fuzztest/src/fuzztest/internal/subprocess.h

use crate::imports::{
    __errno_location, close, construct_with_file, construct_with_file_and_failure_msg, environ, fcntl_2, kill, now,
    pipe, posix_spawn_file_actions_addclose, posix_spawn_file_actions_adddup2, posix_spawn_file_actions_destroy,
    posix_spawn_file_actions_init, posix_spawnp, str_cat_with_c, strdup, strerror, strndup, waitpid, with_perror,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::clock::sleep_for;
use crate::lib::absl::time::time::{Duration, HiRep, Time, add, gt_time};
use crate::lib::absl::types::span::Span;
use crate::lib::future::{async_, future, launch_};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStringFlatHashMap, __optional_destruct_base, __optional_storage_base};
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{Call, CallWithArgs};
use crate::lib::variant::{UnionExitCodeT, __traits_2, variant_2};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapString};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorStringFlatHashMapPolicyString, ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator,
};

impl ExitCodeT {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self { unsafe { std::mem::transmute(number) } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExitCodeT {
    _Unknown,
}

impl SignalT {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self { unsafe { std::mem::transmute(number) } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignalT {
    _Unknown,
}

/// Represents the termination status of a process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminationStatus {
    /// The raw status.
    pub status: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResults {
    /// Termination status.
    pub status: TerminationStatus,
    /// Contents of stdout.
    pub stdout_output: string,
    /// Contents of stderr.
    pub stderr_output: string,
}

impl TerminationStatus {
    /// Constructs TerminationStatus from a raw `status` value, e.g., returned by
    /// the waitpid() system call.
    pub unsafe fn construct(this: *mut Self, status: i32) { (*this).status = status; }

    /// True iff the process exited (wasn't terminated by a signal).
    pub unsafe fn exited(this: *const Self) -> bool { ((*this).status & 0x7f) == 0 }

    /// True iff the process was terminated by a signal.
    pub unsafe fn signaled(this: *const Self) -> bool { (((*this).status & 0x7f) + 1) as i8 as i32 >> 1 > 0 }

    /// If Exited, returns an ExitCodeT.
    /// If Signaled, returns a SignalT.
    pub unsafe fn status(this: *const Self) -> variant_2<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT> {
        if Self::exited(this) {
            return variant_2::<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT>::from_0::<ExitCodeT, ExitCodeT>(
                ExitCodeT::from_raw(((*this).status & 0xff00) >> 8),
            );
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::signaled(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    71,
                    c"Signaled()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<21>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"!Exited && !Signaled\0"),
                ));
            }
        }
        variant_2::<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT>::new::<SignalT, SignalT>(SignalT::from_raw(
            (*this).status & 0x7f,
        ))
    }
}

/// Helper class for running commands in a subprocess.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubProcess {
    pub parent_pipe: [i32; 2],
    pub child_pipe: [i32; 2],
}

impl SubProcess {
    /// Pipe file descriptors pairs. Index 0 is for stdout, index 1 is for stderr.
    pub const STD_OUT_IDX: i32 = 0;

    pub const STD_ERR_IDX: i32 = 1;

    /// Creates parent/child pipes for piping stdout/stderr from child to parent.
    pub unsafe fn create_pipes(this: *mut Self) {
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
            *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(&raw mut t);
            for channel in rt::values(range.begin(), range.end()) {
                let mut pipe_fds = rt::room!([i32; 2]);
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(pipe(&raw mut pipe_fds as *mut i32) == 0) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            111,
                            c"pipe(pipe_fds) == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<19>(
                            with_perror(LogMessage::internal_stream(t_2.live() as *mut LogMessage)),
                            rt::literal(b"Cannot create pipe\0"),
                        ));
                    }
                }
                *(&raw mut (*this).parent_pipe as *mut i32).offset(channel as isize) = pipe_fds[0];
                *(&raw mut (*this).child_pipe as *mut i32).offset(channel as isize) = pipe_fds[1];
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(fcntl_2(*(&raw mut (*this).parent_pipe as *mut i32).offset(channel as isize), 4, 0o4000) != -1)
                    {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            116,
                            c"fcntl(parent_pipe_[channel], 4, 04000) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<30>(
                            with_perror(LogMessage::internal_stream(t_2.live() as *mut LogMessage)),
                            rt::literal(b"Cannot make pipe non-blocking\0"),
                        ));
                    }
                }
            }
        }
    }

    pub unsafe fn close_child_pipes(this: *mut Self) {
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
            *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(&raw mut t);
            for channel in rt::values(range.begin(), range.end()) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(close(*(&raw mut (*this).child_pipe as *mut i32).offset(channel as isize)) != -1) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            123,
                            c"close(child_pipe_[channel]) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<18>(
                            with_perror(LogMessage::internal_stream(t_2.live() as *mut LogMessage)),
                            rt::literal(b"Cannot close pipe\0"),
                        ));
                    }
                }
            }
        }
    }

    pub unsafe fn close_parent_pipes(this: *mut Self) {
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
            *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(&raw mut t);
            for channel in rt::values(range.begin(), range.end()) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(close(*(&raw mut (*this).parent_pipe as *mut i32).offset(channel as isize)) != -1) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            129,
                            c"close(parent_pipe_[channel]) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<18>(
                            with_perror(LogMessage::internal_stream(t_2.live() as *mut LogMessage)),
                            rt::literal(b"Cannot close pipe\0"),
                        ));
                    }
                }
            }
        }
    }

    /// Create file actions, which specify file-related actions to be performed in
    /// the child between the fork() and exec() steps.
    pub unsafe fn create_child_file_actions(this: *mut Self) -> posix_spawn_file_actions_t {
        rt::local!(actions, posix_spawn_file_actions_t);
        let mut err = posix_spawn_file_actions_init(actions);
        {
            rt::temp!(t, LogMessageFatal);
            if !(err == 0) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    140,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_v_i8(
                    LogMessage::shl_i8::<33>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Cannot initialize file actions: \0"),
                    ),
                    &strerror(err),
                ));
            }
        }
        // Close stdin.
        err = posix_spawn_file_actions_addclose(actions, 0);
        {
            rt::temp!(t, LogMessageFatal);
            if !(err == 0) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    145,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_v_i8(
                    LogMessage::shl_i8::<28>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"Cannot add close() action: \0"),
                    ),
                    &strerror(err),
                ));
            }
        }
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
            *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(&raw mut t);
            for channel in rt::values(range.begin(), range.end()) {
                // Close parent-side pipes.
                err = posix_spawn_file_actions_addclose(
                    actions,
                    *(&raw mut (*this).parent_pipe as *mut i32).offset(channel as isize),
                );
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(err == 0) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            150,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_i8(
                            LogMessage::shl_i8::<28>(
                                LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                                rt::literal(b"Cannot add close() action: \0"),
                            ),
                            &strerror(err),
                        ));
                    }
                }
                // Replace stdout/stderr file descriptors with the pipes.
                let fd: i32 = if channel == Self::STD_OUT_IDX { 1 } else { 2 };
                err = posix_spawn_file_actions_adddup2(
                    actions,
                    *(&raw mut (*this).child_pipe as *mut i32).offset(channel as isize),
                    fd,
                );
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(err == 0) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            155,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_i8(
                            LogMessage::shl_i8::<27>(
                                LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                                rt::literal(b"Cannot add dup2() action: \0"),
                            ),
                            &strerror(err),
                        ));
                    }
                }
                err = posix_spawn_file_actions_addclose(
                    actions,
                    *(&raw mut (*this).child_pipe as *mut i32).offset(channel as isize),
                );
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if !(err == 0) {
                        construct_with_file_and_failure_msg(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            157,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_i8(
                            LogMessage::shl_i8::<28>(
                                LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                                rt::literal(b"Cannot add close() action: \0"),
                            ),
                            &strerror(err),
                        ));
                    }
                }
            }
        }
        *actions
    }

    /// Do fork() and exec() in one step, using posix_spawnp().
    pub unsafe fn start_child(
        this: *mut Self,
        command_line: Span<string>,
        environment: *const OptionalStringFlatHashMap,
    ) -> i32 {
        let mut actions = Self::create_child_file_actions(this);
        // Create `argv` and `envp` parameters for exec().
        let argc = command_line.size();
        rt::scoped!(
            vector<*mut i8, allocator<*mut i8>>,
            argv = vector::<*mut i8, allocator<*mut i8>>::with_n(argc.wrapping_add(1))
        );
        let mut i: i32 = 0;
        while (i as usize) < argc {
            *vector::<*mut i8, allocator<*mut i8>>::index_mut(&raw mut argv, i as usize) =
                strndup(string::data(command_line.index(i as usize)), string::size(command_line.index(i as usize)));
            i = i.wrapping_add(1);
        }
        *vector::<*mut i8, allocator<*mut i8>>::index_mut(&raw mut argv, argc) = std::ptr::null_mut::<i8>();
        rt::scoped!(vector<*mut i8, allocator<*mut i8>>, envp = vector::<*mut i8, allocator<*mut i8>>::new());
        if __optional_storage_base::<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>::has_value(
            &raw const (*environment).base.base.base.base.base,
        ) {
            let envc = raw_hash_set_2::<FlatHashMapPolicy<string, string>>::size(OptionalStringFlatHashMap::arrow(
                environment,
            )
                as *const raw_hash_set_2<FlatHashMapPolicy<string, string>>);
            vector::<*mut i8, allocator<*mut i8>>::resize(&raw mut envp, envc.wrapping_add(1));
            let mut i: i32 = 0;
            let range = OptionalStringFlatHashMap::deref(environment);
            let mut begin = raw_hash_set_2::<FlatHashMapPolicy<string, string>>::begin::<map_slot_type<string, string>>(
                range as *const raw_hash_set_2<FlatHashMapPolicy<string, string>>,
            );
            let end = raw_hash_set_2::<FlatHashMapPolicy<string, string>>::end::<map_slot_type<string, string>>(
                range as *const raw_hash_set_2<FlatHashMapPolicy<string, string>>,
            );
            while ne_const_iterator::<RawHashSetIteratorStringFlatHashMapPolicyString>(&raw const begin, &raw const end)
            {
                let parts = raw_hash_set_const_iterator::<RawHashSetIteratorStringFlatHashMapPolicyString>::deref_2::<
                    string,
                    string,
                >(&raw const begin);
                let key = &raw const (*parts).first;
                let value = &raw const (*parts).second;
                {
                    let mut t = rt::room!(AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    rt::temp!(t_4, string);
                    str_cat_with_c(
                        t_4.p(),
                        {
                            t = AlphaNum::from_string(key);
                            &raw const t
                        },
                        {
                            t_2 = AlphaNum::new(c"=".as_ptr());
                            &raw const t_2
                        },
                        {
                            t_3 = AlphaNum::from_string(value);
                            &raw const t_3
                        },
                    );
                    *vector::<*mut i8, allocator<*mut i8>>::index_mut(&raw mut envp, {
                        let v = i;
                        i = v.wrapping_add(1);
                        v
                    } as usize) = strdup(string::c_str(t_4.live()));
                }
                raw_hash_set_const_iterator::<RawHashSetIteratorStringFlatHashMapPolicyString>::inc(&raw mut begin);
            }
            *vector::<*mut i8, allocator<*mut i8>>::index_mut(&raw mut envp, envc) = std::ptr::null_mut::<i8>();
        }
        let mut child_pid: i32 = 0;
        let mut err = posix_spawnp(
            &raw mut child_pid,
            *vector::<*mut i8, allocator<*mut i8>>::index_mut(&raw mut argv, 0),
            &raw const actions,
            std::ptr::null::<posix_spawnattr_t>(),
            vector::<*mut i8, allocator<*mut i8>>::data_mut(&raw mut argv),
            if __optional_storage_base::<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>::has_value(
                &raw const (*environment).base.base.base.base.base,
            ) {
                vector::<*mut i8, allocator<*mut i8>>::data_mut(&raw mut envp)
            } else {
                *environ.p()
            },
        );
        {
            rt::temp!(t, LogMessageFatal);
            if !(err == 0) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    193,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
                    with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                    rt::literal(b"Cannot spawn child process.\0"),
                ));
            }
        }
        // Free up the used parameters.
        for p in rt::values(
            vector::<*mut i8, allocator<*mut i8>>::begin_mut(&raw mut argv).__i,
            vector::<*mut i8, allocator<*mut i8>>::end_mut(&raw mut argv).__i,
        ) {
            rt::free(p as *mut rt::c_void);
        }
        for p in rt::values(
            vector::<*mut i8, allocator<*mut i8>>::begin_mut(&raw mut envp).__i,
            vector::<*mut i8, allocator<*mut i8>>::end_mut(&raw mut envp).__i,
        ) {
            rt::free(p as *mut rt::c_void);
        }
        err = posix_spawn_file_actions_destroy(&raw mut actions);
        {
            rt::temp!(t, LogMessageFatal);
            if !(err == 0) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    200,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<29>(
                    with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                    rt::literal(b"Cannot destroy file actions.\0"),
                ));
            }
        }
        child_pid
    }
}

pub unsafe fn should_retry(e: i32) -> bool { e == 4 || e == 11 || e == 11 }

impl SubProcess {
    pub unsafe fn read_child_output(
        this: *mut Self,
        mut on_stdout_output: FunctionRef<unsafe fn(usize, string_view)>,
        mut on_stderr_output: FunctionRef<unsafe fn(usize, string_view)>,
    ) {
        // Set up poll()-ing the pipes.
        let fd_count: i32 = 2;
        let mut pfd = rt::room!([pollfd; 2]);
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
            *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(&raw mut t);
            for channel in rt::values(range.begin(), range.end()) {
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd =
                    *(&raw mut (*this).parent_pipe as *mut i32).offset(channel as isize);
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).events = 1;
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).revents = 0;
            }
        }
        // Loop reading stdout and stderr from the child process.
        let mut fd_remain = fd_count;
        rt::local!(buf, [i8; 4096]);
        while fd_remain > 0 {
            let ret_ = poll(&raw mut pfd as *mut pollfd, fd_count as usize, -1);
            if ret_ == -1 && !should_retry(*__errno_location()) {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        228,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<14>(
                        with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                        rt::literal(b"Cannot poll()\0"),
                    ));
                }
            } else if ret_ == 0 {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        230,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<19>(
                        with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                        rt::literal(b"Impossible timeout\0"),
                    ));
                }
            } else if ret_ > 0 {
                {
                    let mut t = rt::room!([i32; 2]);
                    *(&raw mut t as *mut i32) = Self::STD_OUT_IDX;
                    *(&raw mut t as *mut i32).add(1) = Self::STD_ERR_IDX;
                    let range = initializer_list::<i32>::of(&raw mut t);
                    for channel in rt::values(range.begin(), range.end()) {
                        // According to the poll() spec, use -1 for ignored entries.
                        if (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd == -1 {
                            continue;
                        }
                        if ((*(&raw mut pfd as *mut pollfd).offset(channel as isize)).revents as i32 & (1 | 0x010)) != 0
                        {
                            let n = read(
                                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd,
                                buf as *mut rt::c_void,
                                rt::len(buf),
                            );
                            if n > 0 {
                                let on_output = *if channel == Self::STD_OUT_IDX {
                                    &raw mut on_stdout_output
                                } else {
                                    &raw mut on_stderr_output
                                };
                                on_output.call_3(string_view::with_s(buf as *const i8, n as usize));
                            } else if n == 0 || !should_retry(*__errno_location()) {
                                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd = -1;
                                fd_remain = fd_remain.wrapping_sub(1);
                            }
                        } else if ((*(&raw mut pfd as *mut pollfd).offset(channel as isize)).revents as i32
                            & (8 | 0x020))
                            != 0
                        {
                            (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd = -1;
                            fd_remain = fd_remain.wrapping_sub(1);
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn wait(pid: i32) -> i32 {
    let mut status: i32 = 0;
    loop {
        let ret_ = waitpid(pid, &raw mut status, 0);
        if !(ret_ == -1 && should_retry(*__errno_location())) {
            if ret_ == pid && ((status & 0x7f) == 0 || ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        267,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<13>(
                        with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                        rt::literal(b"wait() error\0"),
                    ));
                }
            }
        }
    }
}

/// TODO(lszekeres): Consider optimizing this further by eliminating polling.
/// Could potentially be done using pselect() to wait for SIGCHLD with a timeout.
/// I.e., by setting all args to null, except timeout with a sigmask for SIGCHLD.
pub unsafe fn wait_with_stop_checker(pid: i32, should_stop: FunctionRef<unsafe fn(usize) -> bool>) -> i32 {
    let mut status: i32 = 0;
    let sleep_duration = Duration { rep_hi: HiRep { lo: 0, hi: 0 }, rep_lo: 400000000 };
    loop {
        let ret_ = waitpid(pid, &raw mut status, 1);
        if !(ret_ == -1 && should_retry(*__errno_location())) {
            if ret_ == 0 {
                // Still running.
                if should_stop.call_2() {
                    {
                        rt::temp!(t, LogMessageFatal);
                        if !(kill(pid, 15) == 0) {
                            construct_with_file_and_failure_msg(
                                t.p(),
                                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                                284,
                                c"kill(pid, 15) == 0".as_ptr(),
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<14>(
                                with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                                rt::literal(b"Cannot kill()\0"),
                            ));
                        }
                    }
                    return wait(pid);
                } else {
                    sleep_for(sleep_duration);
                    continue;
                }
            } else if ret_ == pid && ((status & 0x7f) == 0 || ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        293,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<14>(
                        with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                        rt::literal(b"wait() error.\0"),
                    ));
                }
            }
        }
    }
}

impl SubProcess {
    pub unsafe fn run(
        this: *mut Self,
        command_line: Span<string>,
        on_stdout_output: FunctionRef<unsafe fn(usize, string_view)>,
        on_stderr_output: FunctionRef<unsafe fn(usize, string_view)>,
        mut should_stop: FunctionRef<unsafe fn(usize) -> bool>,
        environment: *const OptionalStringFlatHashMap,
    ) -> TerminationStatus {
        Self::create_pipes(this);
        let mut child_pid = Self::start_child(this, command_line, environment);
        Self::close_child_pipes(this);
        let mut status = rt::room!(future);
        async_(
            &raw mut status,
            launch_::ASYNC,
            &mut Some(wait_with_stop_checker as unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32),
            &raw mut child_pid,
            &raw mut should_stop,
        );
        let _status = rt::guard(&raw mut status);
        Self::read_child_output(this, on_stdout_output, on_stderr_output);
        Self::close_parent_pipes(this);
        {
            rt::local!(v = TerminationStatus::construct(future::get(&raw mut status)));
            *v
        }
    }
}

/// Runs `command_line` in a subprocess and passes through its stdout/stderr to
/// `on_stdout_output` and `on_stderr_output` callbacks. Environment variables
/// can be set via `environment` if it is not std::nullopt, otherwise environment
/// will be inherited from the current process (`environ`). If the optional
/// `should_stop` callback is provided, it will be periodically called: process
/// would be terminated when it returns true.
pub unsafe fn run_command_with_callbacks(
    command_line: Span<string>,
    on_stdout_output: FunctionRef<unsafe fn(usize, string_view)>,
    on_stderr_output: FunctionRef<unsafe fn(usize, string_view)>,
    should_stop: FunctionRef<unsafe fn(usize) -> bool>,
    environment: *const OptionalStringFlatHashMap,
) -> TerminationStatus {
    let mut proc = rt::room!(SubProcess);
    SubProcess::run(&raw mut proc, command_line, on_stdout_output, on_stderr_output, should_stop, environment)
}

/// Runs `command_line` in a subprocess and returns the run results that captures
/// the stdout/stderr as strings. Environment variables
/// can be set via `environment` if it is not std::nullopt, otherwise environment
/// will be inherited from the current process (`environ`). `environment`. If
/// optional `timeout` is provided, the process is terminated after the given
/// timeout. The timeout will be rounded up to seconds.
pub unsafe fn run_command(
    ret: *mut RunResults,
    command_line: Span<string>,
    environment: *const OptionalStringFlatHashMap,
    timeout: Duration,
) {
    let wait_until = add(now(), timeout);
    rt::scoped!(string, stdout_str = string::new());
    rt::scoped!(string, stderr_str = string::new());
    let status = run_command_with_callbacks(
        command_line,
        FunctionRef::<unsafe fn(usize, string_view)>::new::<*mut RunCommandClosure_2, RunCommandClosure_2>(
            &mut RunCommandClosure_2 { stdout_str: &raw mut stdout_str },
        ),
        FunctionRef::<unsafe fn(usize, string_view)>::new::<*mut RunCommandClosure_3, RunCommandClosure_3>(
            &mut RunCommandClosure_3 { stderr_str: &raw mut stderr_str },
        ),
        FunctionRef::<unsafe fn(usize) -> bool>::new::<*mut RunCommandClosure, RunCommandClosure>(
            &mut RunCommandClosure { wait_until },
        ),
        environment,
    );
    *ret = RunResults {
        status,
        stdout_output: string::new_move(&raw mut stdout_str),
        stderr_output: string::new_move(&raw mut stderr_str),
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommandClosure_2 {
    pub stdout_str: *mut string,
}

impl RunCommandClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, output: string_view) {
        string::append_string_view((*this).stdout_str, output);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommandClosure_3 {
    pub stderr_str: *mut string,
}

impl RunCommandClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, output: string_view) {
        string::append_string_view((*this).stderr_str, output);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommandClosure {
    pub wait_until: Time,
}

impl RunCommandClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { gt_time(now(), (*this).wait_until) }
}

rt::forward!(RunCommandClosure_2 as CallWithArgs<string_view, ()>: call(this: *const Self, output: string_view) = Self::call);
rt::forward!(RunCommandClosure_3 as CallWithArgs<string_view, ()>: call(this: *const Self, output: string_view) = Self::call);
rt::forward!(RunCommandClosure as Call<bool, 0, (), ()>: call(this: *const Self) -> bool = Self::call);

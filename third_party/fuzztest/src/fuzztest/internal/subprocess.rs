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

use std::ptr;
use crate::imports::{
    __errno_location, close, construct_with_file, construct_with_file_and_failure_msg, environ, fcntl_2, kill, now,
    pipe, posix_spawn_file_actions_addclose, posix_spawn_file_actions_adddup2, posix_spawn_file_actions_destroy,
    posix_spawn_file_actions_init, posix_spawnp, str_cat_with_alpha_num, strdup, strerror, strndup, waitpid,
    with_perror,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::nullguard::NullGuardI8;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::clock::sleep_for;
use crate::lib::absl::time::time::{Duration, HiRep, add, gt_time};
use crate::lib::absl::types::span::Span;
use crate::lib::future::{async_, future, launch_};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStringFlatHashMap, __optional_destruct_base, __optional_storage_base};
use crate::lib::spawn::posix_spawn_file_actions_t;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::variant::{UnionExitCodeT, __traits_2, variant_3};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapString};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_const_iterator_2, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self, status: i32) { self.m().status = status; }

    /// True iff the process exited (wasn't terminated by a signal).
    pub unsafe fn exited(&self) -> bool { (self.status & 0x7f) == 0 }

    /// True iff the process was terminated by a signal.
    pub unsafe fn signaled(&self) -> bool { ((self.status & 0x7f) + 1) as i8 as i32 >> 1 > 0 }

    /// If Exited, returns an ExitCodeT.
    /// If Signaled, returns a SignalT.
    pub unsafe fn status(&self) -> variant_3<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT> {
        if self.exited() {
            return variant_3::from_0::<_, ExitCodeT>(ExitCodeT::from_raw((self.status & 0xff00) >> 8));
        }
        if !self.signaled() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                71,
                c"Signaled()".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<21>(Ptr::new(rt::literal(b"!Exited && !Signaled\0"))));
        }
        variant_3::new::<_, SignalT>(SignalT::from_raw(self.status & 0x7f))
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
    pub unsafe fn create_pipes(&self) {
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
        *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
        let range = initializer_list::<i32>::of(t.p().raw());
        for channel in rt::values(range.begin(), range.end()) {
            let mut pipe_fds = rt::room!([i32; 2]);
            if !(pipe(pipe_fds.p().raw() as *mut i32) == 0) {
                rt::temp!(t_2, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_2.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    111,
                    c"pipe(pipe_fds) == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t_2.live().internal_stream().raw()))
                        .shl_i8::<19>(Ptr::new(rt::literal(b"Cannot create pipe\0"))),
                );
            }
            *self.parent_pipe.p().cast::<i32>().offset(channel as isize).m() = pipe_fds[0];
            *self.child_pipe.p().cast::<i32>().offset(channel as isize).m() = pipe_fds[1];
            if !(fcntl_2(*self.parent_pipe.p().cast::<i32>().offset(channel as isize), 4, 0o4000) != -1) {
                rt::temp!(t_2, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_2.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    116,
                    c"fcntl(parent_pipe_[channel], 4, 04000) != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t_2.live().internal_stream().raw()))
                        .shl_i8::<30>(Ptr::new(rt::literal(b"Cannot make pipe non-blocking\0"))),
                );
            }
        }
    }

    pub unsafe fn close_child_pipes(&self) {
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
        *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
        let range = initializer_list::<i32>::of(t.p().raw());
        for channel in rt::values(range.begin(), range.end()) {
            if !(close(*self.child_pipe.p().cast::<i32>().offset(channel as isize)) != -1) {
                rt::temp!(t_2, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_2.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    123,
                    c"close(child_pipe_[channel]) != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t_2.live().internal_stream().raw()))
                        .shl_i8::<18>(Ptr::new(rt::literal(b"Cannot close pipe\0"))),
                );
            }
        }
    }

    pub unsafe fn close_parent_pipes(&self) {
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
        *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
        let range = initializer_list::<i32>::of(t.p().raw());
        for channel in rt::values(range.begin(), range.end()) {
            if !(close(*self.parent_pipe.p().cast::<i32>().offset(channel as isize)) != -1) {
                rt::temp!(t_2, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_2.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    129,
                    c"close(parent_pipe_[channel]) != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t_2.live().internal_stream().raw()))
                        .shl_i8::<18>(Ptr::new(rt::literal(b"Cannot close pipe\0"))),
                );
            }
        }
    }

    /// Create file actions, which specify file-related actions to be performed in
    /// the child between the fork() and exec() steps.
    pub unsafe fn create_child_file_actions(&self) -> posix_spawn_file_actions_t {
        rt::local!(actions, posix_spawn_file_actions_t);
        let mut err = posix_spawn_file_actions_init(actions.raw());
        if !(err == 0) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                140,
                c"err == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<33>(Ptr::new(rt::literal(b"Cannot initialize file actions: \0")))
                    .shl_value::<NullGuardI8>(Ptr::to(&mut Ptr::new(strerror(err)))),
            );
        }
        // Close stdin.
        err = posix_spawn_file_actions_addclose(actions.raw(), 0);
        if !(err == 0) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                145,
                c"err == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<28>(Ptr::new(rt::literal(b"Cannot add close() action: \0")))
                    .shl_value::<NullGuardI8>(Ptr::to(&mut Ptr::new(strerror(err)))),
            );
        }
        {
            let mut t = rt::room!([i32; 2]);
            *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
            *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(t.p().raw());
            for channel in rt::values(range.begin(), range.end()) {
                // Close parent-side pipes.
                err = posix_spawn_file_actions_addclose(
                    actions.raw(),
                    *self.parent_pipe.p().cast::<i32>().offset(channel as isize),
                );
                if !(err == 0) {
                    rt::temp!(t_2, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t_2.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        150,
                        c"err == 0".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(
                        t_2.live()
                            .internal_stream()
                            .shl_i8::<28>(Ptr::new(rt::literal(b"Cannot add close() action: \0")))
                            .shl_value::<NullGuardI8>(Ptr::to(&mut Ptr::new(strerror(err)))),
                    );
                }
                // Replace stdout/stderr file descriptors with the pipes.
                let fd: i32 = if channel == Self::STD_OUT_IDX { 1 } else { 2 };
                err = posix_spawn_file_actions_adddup2(
                    actions.raw(),
                    *self.child_pipe.p().cast::<i32>().offset(channel as isize),
                    fd,
                );
                if !(err == 0) {
                    rt::temp!(t_2, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t_2.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        155,
                        c"err == 0".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(
                        t_2.live()
                            .internal_stream()
                            .shl_i8::<27>(Ptr::new(rt::literal(b"Cannot add dup2() action: \0")))
                            .shl_value::<NullGuardI8>(Ptr::to(&mut Ptr::new(strerror(err)))),
                    );
                }
                err = posix_spawn_file_actions_addclose(
                    actions.raw(),
                    *self.child_pipe.p().cast::<i32>().offset(channel as isize),
                );
                if !(err == 0) {
                    rt::temp!(t_2, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t_2.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        157,
                        c"err == 0".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(
                        t_2.live()
                            .internal_stream()
                            .shl_i8::<28>(Ptr::new(rt::literal(b"Cannot add close() action: \0")))
                            .shl_value::<NullGuardI8>(Ptr::to(&mut Ptr::new(strerror(err)))),
                    );
                }
            }
        }
        *actions
    }

    /// Do fork() and exec() in one step, using posix_spawnp().
    pub unsafe fn start_child(&self, command_line: Span<string>, environment: Ptr<OptionalStringFlatHashMap>) -> i32 {
        let mut actions = self.create_child_file_actions();
        // Create `argv` and `envp` parameters for exec().
        let argc = command_line.size();
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            argv = vector::<Ptr<i8>, allocator<Ptr<i8>>>::with_n(argc.wrapping_add(1))
        );
        let mut i: i32 = 0;
        while (i as usize) < argc {
            *argv.index_mut(i as usize).m() =
                Ptr::new(strndup(command_line.index(i as usize).data().raw(), command_line.index(i as usize).size()));
            i = i.wrapping_add(1);
        }
        *argv.index_mut(argc).m() = Ptr::null();
        rt::scoped!(vector<Ptr<i8>, allocator<Ptr<i8>>>, envp = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new());
        if __optional_storage_base::<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>::has_value(
            &environment.base,
        ) {
            let envc = raw_hash_set_2::<FlatHashMapPolicy<string, string>>::size(&environment);
            envp.resize(envc.wrapping_add(1));
            let mut i: i32 = 0;
            let range = (*environment).deref();
            let begin =
                raw_hash_set_2::<FlatHashMapPolicy<string, string>>::begin::<map_slot_type<string, string>>(&*range);
            let end =
                raw_hash_set_2::<FlatHashMapPolicy<string, string>>::end::<map_slot_type<string, string>>(&*range);
            while ne_const_iterator_2(begin.p(), end.p()) {
                {
                    let parts = begin.deref::<pair<string, string>>();
                    let key = parts.first.p();
                    let value = parts.second.p();
                    let mut t = AlphaNum::from_string(key);
                    let mut t_2 = AlphaNum::new(c"=".p());
                    let mut t_3 = AlphaNum::from_string(value);
                    rt::temp!(t_4, string);
                    str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
                    *envp
                        .index_mut({
                            let v = i;
                            i = v.wrapping_add(1);
                            v
                        } as usize)
                        .m() = Ptr::new(strdup(t_4.live().c_str().raw()));
                }
                begin.inc();
            }
            *envp.index_mut(envc).m() = Ptr::null();
        }
        let mut child_pid: i32 = 0;
        let mut err = posix_spawnp(
            child_pid.p().raw(),
            (*argv.index_mut(0)).raw(),
            actions.p().raw(),
            ptr::null(),
            argv.data_mut().raw(),
            (if __optional_storage_base::<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>::has_value(
                &environment.base,
            ) {
                envp.data_mut()
            } else {
                *environ.p()
            })
            .raw(),
        );
        if !(err == 0) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                193,
                c"err == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*with_perror(t.live().internal_stream().raw()))
                    .shl_i8::<28>(Ptr::new(rt::literal(b"Cannot spawn child process.\0"))),
            );
        }
        // Free up the used parameters.
        for p in rt::values(argv.begin_mut().__i, argv.end_mut().__i) {
            rt::free(p.cast::<rt::c_void>());
        }
        for p in rt::values(envp.begin_mut().__i, envp.end_mut().__i) {
            rt::free(p.cast::<rt::c_void>());
        }
        err = posix_spawn_file_actions_destroy(actions.p().raw());
        if !(err == 0) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                200,
                c"err == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*with_perror(t.live().internal_stream().raw()))
                    .shl_i8::<29>(Ptr::new(rt::literal(b"Cannot destroy file actions.\0"))),
            );
        }
        child_pid
    }
}

pub unsafe fn should_retry(e: i32) -> bool { e == 4 || e == 11 || e == 11 }

impl SubProcess {
    pub unsafe fn read_child_output(
        &self,
        mut on_stdout_output: FunctionRef<unsafe fn(usize, string_view)>,
        mut on_stderr_output: FunctionRef<unsafe fn(usize, string_view)>,
    ) {
        // Set up poll()-ing the pipes.
        let fd_count: i32 = 2;
        let mut pfd = rt::room!([pollfd; 2]);
        {
            let mut t = rt::room!([i32; 2]);
            *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
            *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
            let range = initializer_list::<i32>::of(t.p().raw());
            for channel in rt::values(range.begin(), range.end()) {
                pfd.p().cast::<pollfd>().offset(channel as isize).m().fd =
                    *self.parent_pipe.p().cast::<i32>().offset(channel as isize);
                pfd.p().cast::<pollfd>().offset(channel as isize).m().events = 1;
                pfd.p().cast::<pollfd>().offset(channel as isize).m().revents = 0;
            }
        }
        // Loop reading stdout and stderr from the child process.
        let mut fd_remain = fd_count;
        rt::local!(buf, [i8; 4096]);
        while fd_remain > 0 {
            let ret_ = poll(pfd.p().raw() as *mut pollfd, fd_count as usize, -1);
            if ret_ == -1 && !should_retry(*__errno_location()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    228,
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t.live().internal_stream().raw()))
                        .shl_i8::<14>(Ptr::new(rt::literal(b"Cannot poll()\0"))),
                );
            } else if ret_ == 0 {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    230,
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t.live().internal_stream().raw()))
                        .shl_i8::<19>(Ptr::new(rt::literal(b"Impossible timeout\0"))),
                );
            } else if ret_ > 0 {
                let mut t = rt::room!([i32; 2]);
                *t.p().cast::<i32>().m() = Self::STD_OUT_IDX;
                *t.p().cast::<i32>().add(1).m() = Self::STD_ERR_IDX;
                let range = initializer_list::<i32>::of(t.p().raw());
                for channel in rt::values(range.begin(), range.end()) {
                    // According to the poll() spec, use -1 for ignored entries.
                    if pfd.p().cast::<pollfd>().offset(channel as isize).fd == -1 {
                        continue;
                    }
                    if (pfd.p().cast::<pollfd>().offset(channel as isize).revents as i32 & (1 | 0x010)) != 0 {
                        let n = read(
                            pfd.p().cast::<pollfd>().offset(channel as isize).fd,
                            buf.raw() as *mut rt::c_void,
                            rt::len(buf),
                        );
                        if n > 0 {
                            let on_output =
                                *if channel == Self::STD_OUT_IDX { on_stdout_output.p() } else { on_stderr_output.p() };
                            on_output.call_3(string_view::with_value(buf.cast(), n as usize));
                        } else if n == 0 || !should_retry(*__errno_location()) {
                            pfd.p().cast::<pollfd>().offset(channel as isize).m().fd = -1;
                            fd_remain = fd_remain.wrapping_sub(1);
                        }
                    } else if (pfd.p().cast::<pollfd>().offset(channel as isize).revents as i32 & (8 | 0x020)) != 0 {
                        pfd.p().cast::<pollfd>().offset(channel as isize).m().fd = -1;
                        fd_remain = fd_remain.wrapping_sub(1);
                    }
                }
            }
        }
    }
}

pub unsafe fn wait(pid: i32) -> i32 {
    let mut status: i32 = 0;
    loop {
        let ret_ = waitpid(pid, status.p().raw(), 0);
        if !(ret_ == -1 && should_retry(*__errno_location())) {
            if ret_ == pid && ((status & 0x7f) == 0 || ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    267,
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t.live().internal_stream().raw()))
                        .shl_i8::<13>(Ptr::new(rt::literal(b"wait() error\0"))),
                );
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
        let ret_ = waitpid(pid, status.p().raw(), 1);
        if !(ret_ == -1 && should_retry(*__errno_location())) {
            if ret_ == 0 {
                // Still running.
                if should_stop.call() {
                    if !(kill(pid, 15) == 0) {
                        rt::temp!(t, LogMessageFatal);
                        construct_with_file_and_failure_msg(
                            t.p().raw(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            284,
                            c"kill(pid, 15) == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(
                            (*with_perror(t.live().internal_stream().raw()))
                                .shl_i8::<14>(Ptr::new(rt::literal(b"Cannot kill()\0"))),
                        );
                    }
                    return wait(pid);
                } else {
                    sleep_for(sleep_duration);
                    continue;
                }
            } else if ret_ == pid && ((status & 0x7f) == 0 || ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                rt::temp!(t, LogMessageFatal);
                construct_with_file(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    293,
                );
                rt::zeroed!(Voidify).and(
                    (*with_perror(t.live().internal_stream().raw()))
                        .shl_i8::<14>(Ptr::new(rt::literal(b"wait() error.\0"))),
                );
            }
        }
    }
}

impl SubProcess {
    pub unsafe fn run(
        &self,
        command_line: Span<string>,
        on_stdout_output: FunctionRef<unsafe fn(usize, string_view)>,
        on_stderr_output: FunctionRef<unsafe fn(usize, string_view)>,
        mut should_stop: FunctionRef<unsafe fn(usize) -> bool>,
        environment: Ptr<OptionalStringFlatHashMap>,
    ) -> TerminationStatus {
        self.create_pipes();
        let mut child_pid = self.start_child(command_line, environment);
        self.close_child_pipes();
        rt::object!(future, mut status = async_(launch_::ASYNC, Ptr::to(&mut Some(wait_with_stop_checker as unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32)), child_pid.p(), should_stop.p()));
        self.read_child_output(on_stdout_output, on_stderr_output);
        self.close_parent_pipes();
        rt::local!(v = TerminationStatus::construct(status.get()));
        *v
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
    environment: Ptr<OptionalStringFlatHashMap>,
) -> TerminationStatus {
    let proc = rt::room!(SubProcess);
    proc.run(command_line, on_stdout_output, on_stderr_output, should_stop, environment)
}

/// Runs `command_line` in a subprocess and returns the run results that captures
/// the stdout/stderr as strings. Environment variables
/// can be set via `environment` if it is not std::nullopt, otherwise environment
/// will be inherited from the current process (`environ`). `environment`. If
/// optional `timeout` is provided, the process is terminated after the given
/// timeout. The timeout will be rounded up to seconds.
pub unsafe fn run_command(
    ret: Ptr<RunResults>,
    command_line: Span<string>,
    environment: Ptr<OptionalStringFlatHashMap>,
    timeout: Duration,
) {
    let wait_until = add(now(), timeout);
    rt::scoped!(string, stdout_str = string::new());
    rt::scoped!(string, stderr_str = string::new());
    let status = run_command_with_callbacks(
        command_line,
        rt::function_ref!({
            let stdout_str = stdout_str.p();
            move |output: string_view| {
                stdout_str.append_string_view(output);
            }
        }),
        rt::function_ref!({
            let stderr_str = stderr_str.p();
            move |output: string_view| {
                stderr_str.append_string_view(output);
            }
        }),
        rt::function_ref!(move || gt_time(now(), wait_until)),
        environment,
    );
    *ret.m() = RunResults {
        status,
        stdout_output: string::new_move(stdout_str.p()),
        stderr_output: string::new_move(stderr_str.p()),
    };
}

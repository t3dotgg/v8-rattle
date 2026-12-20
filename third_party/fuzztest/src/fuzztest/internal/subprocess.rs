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
    Now, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, WithPerror, __errno_location, close, ctor_i8_ptr_i32,
    ctor_i8_ptr_i32_i8_ptr, environ, fcntl_c695b, kill, pipe, posix_spawn_file_actions_addclose,
    posix_spawn_file_actions_adddup2, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init, posix_spawnp,
    strdup, strerror, strndup, waitpid,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_0a2f, __optional_storage_base_380b};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417};
use crate::lib::__vector::vector::vector_i8_ptr;
use crate::lib::future::{async__fn_i32_ref_FunctionRef_fn_ref, future_i32, launch_};
use crate::lib::initializer_list::initializer_list;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{FunctionRef, absl_FunctionRef_fn_f1771};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::time::clock::SleepFor;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, Duration_HiRep, Time, op_add, op_gt};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::variant::variant_ExitCodeT_SignalT;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_string_string, flat_hash_map_string_string_e516,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_string_string;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_const_iterator_3b3d9,
};

impl TerminationStatus {
    /// Constructs TerminationStatus from a raw `status` value, e.g., returned by
    /// the waitpid() system call.
    pub unsafe fn ctor(this: *mut Self, status: i32) { (*this).status_ = status; }

    /// True iff the process exited (wasn't terminated by a signal).
    pub unsafe fn Exited(this: *const Self) -> bool { ((*this).status_ & 0x7f) == 0 }

    /// True iff the process was terminated by a signal.
    pub unsafe fn Signaled(this: *const Self) -> bool { ((*this).status_ & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 }

    /// If Exited, returns an ExitCodeT.
    /// If Signaled, returns a SignalT.
    pub unsafe fn Status(this: *const Self) -> variant_ExitCodeT_SignalT {
        if Self::Exited(this) {
            return variant_ExitCodeT_SignalT::__Cr_new_T_1199_190ad(((*this).status_ & 0xff00) >> 8);
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            if !Self::Signaled(this) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    71,
                    c"Signaled()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<21>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"!Exited && !Signaled".as_ptr() as *const [i8; 21],
                ));
            }
        }
        variant_ExitCodeT_SignalT::__Cr_new_T_1199_7e8d7((*this).status_ & 0x7f)
    }
}

/// Helper class for running commands in a subprocess.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubProcess {
    pub parent_pipe_: [i32; 2],
    pub child_pipe_: [i32; 2],
}

impl SubProcess {
    /// Pipe file descriptors pairs. Index 0 is for stdout, index 1 is for stderr.
    pub const kStdOutIdx: i32 = 0;

    pub const kStdErrIdx: i32 = 1;

    /// Creates parent/child pipes for piping stdout/stderr from child to parent.
    pub unsafe fn CreatePipes(this: *mut Self) {
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = Self::kStdOutIdx;
            *(&raw mut t_1 as *mut i32).add(1) = Self::kStdErrIdx;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for channel in rt::values(range_1.begin(), range_1.end()) {
                let mut pipe_fds = rt::room!([i32; 2]);
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if pipe(&raw mut pipe_fds as *mut i32) != 0 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            111,
                            c"pipe(pipe_fds) == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<19>(
                            WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                            c"Cannot create pipe".as_ptr() as *const [i8; 19],
                        ));
                    }
                }
                *(&raw mut (*this).parent_pipe_ as *mut i32).offset(channel as isize) = pipe_fds[0];
                *(&raw mut (*this).child_pipe_ as *mut i32).offset(channel as isize) = pipe_fds[1];
                {
                    rt::temp!(t_3, LogMessageFatal);
                    if fcntl_c695b(*(&raw mut (*this).parent_pipe_ as *mut i32).offset(channel as isize), 4, 0o4000)
                        == -1
                    {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_3.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            116,
                            c"fcntl(parent_pipe_[channel], 4, 04000) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<30>(
                            WithPerror(LogMessage::InternalStream(t_3.live() as *mut LogMessage)),
                            c"Cannot make pipe non-blocking".as_ptr() as *const [i8; 30],
                        ));
                    }
                }
            }
        }
    }

    pub unsafe fn CloseChildPipes(this: *mut Self) {
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = Self::kStdOutIdx;
            *(&raw mut t_1 as *mut i32).add(1) = Self::kStdErrIdx;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for channel in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if close(*(&raw mut (*this).child_pipe_ as *mut i32).offset(channel as isize)) == -1 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            123,
                            c"close(child_pipe_[channel]) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<18>(
                            WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                            c"Cannot close pipe".as_ptr() as *const [i8; 18],
                        ));
                    }
                }
            }
        }
    }

    pub unsafe fn CloseParentPipes(this: *mut Self) {
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = Self::kStdOutIdx;
            *(&raw mut t_1 as *mut i32).add(1) = Self::kStdErrIdx;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for channel in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if close(*(&raw mut (*this).parent_pipe_ as *mut i32).offset(channel as isize)) == -1 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            129,
                            c"close(parent_pipe_[channel]) != -1".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<18>(
                            WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                            c"Cannot close pipe".as_ptr() as *const [i8; 18],
                        ));
                    }
                }
            }
        }
    }

    /// Create file actions, which specify file-related actions to be performed in
    /// the child between the fork() and exec() steps.
    pub unsafe fn CreateChildFileActions(this: *mut Self) -> posix_spawn_file_actions_t {
        rt::local!(actions, posix_spawn_file_actions_t);
        let mut err = posix_spawn_file_actions_init(actions);
        {
            rt::temp!(t_1, LogMessageFatal);
            if err != 0 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    140,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_ptr(
                    LogMessage::op_shl_i8_array_ref::<33>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"Cannot initialize file actions: ".as_ptr() as *const [i8; 33],
                    ),
                    &strerror(err),
                ));
            }
        }
        // Close stdin.
        err = posix_spawn_file_actions_addclose(actions, 0);
        {
            rt::temp!(t_2, LogMessageFatal);
            if err != 0 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    145,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_ptr(
                    LogMessage::op_shl_i8_array_ref::<28>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"Cannot add close() action: ".as_ptr() as *const [i8; 28],
                    ),
                    &strerror(err),
                ));
            }
        }
        {
            let mut t_3 = rt::room!([i32; 2]);
            *(&raw mut t_3 as *mut i32) = Self::kStdOutIdx;
            *(&raw mut t_3 as *mut i32).add(1) = Self::kStdErrIdx;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_3 as *const i32, __size_: 2 };
            for channel in rt::values(range_1.begin(), range_1.end()) {
                // Close parent-side pipes.
                err = posix_spawn_file_actions_addclose(
                    actions,
                    *(&raw mut (*this).parent_pipe_ as *mut i32).offset(channel as isize),
                );
                {
                    rt::temp!(t_4, LogMessageFatal);
                    if err != 0 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_4.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            150,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<28>(
                                LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                                c"Cannot add close() action: ".as_ptr() as *const [i8; 28],
                            ),
                            &strerror(err),
                        ));
                    }
                }
                // Replace stdout/stderr file descriptors with the pipes.
                let fd: i32 = if channel == Self::kStdOutIdx { 1 } else { 2 };
                err = posix_spawn_file_actions_adddup2(
                    actions,
                    *(&raw mut (*this).child_pipe_ as *mut i32).offset(channel as isize),
                    fd,
                );
                {
                    rt::temp!(t_5, LogMessageFatal);
                    if err != 0 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_5.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            155,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<27>(
                                LogMessage::InternalStream(t_5.live() as *mut LogMessage),
                                c"Cannot add dup2() action: ".as_ptr() as *const [i8; 27],
                            ),
                            &strerror(err),
                        ));
                    }
                }
                err = posix_spawn_file_actions_addclose(
                    actions,
                    *(&raw mut (*this).child_pipe_ as *mut i32).offset(channel as isize),
                );
                {
                    rt::temp!(t_6, LogMessageFatal);
                    if err != 0 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_6.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                            157,
                            c"err == 0".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_ptr(
                            LogMessage::op_shl_i8_array_ref::<28>(
                                LogMessage::InternalStream(t_6.live() as *mut LogMessage),
                                c"Cannot add close() action: ".as_ptr() as *const [i8; 28],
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
    pub unsafe fn StartChild(
        this: *mut Self,
        command_line: Span<basic_string<i8>>,
        environment: *const __Cr_optional_695cf<flat_hash_map_string_string_e516, __optional_move_base_0a2f>,
    ) -> i32 {
        let mut actions = Self::CreateChildFileActions(this);
        // Create `argv` and `envp` parameters for exec().
        let argc = command_line.size();
        rt::local!(argv, vector_i8_ptr);
        vector_i8_ptr::__Cr_ctor_usize_62ffd(argv, argc.wrapping_add(1));
        let _argv = rt::guard(argv);
        let mut i: i32 = 0;
        while (i as usize) < argc {
            *vector_i8_ptr::op_index(argv, i as usize) = strndup(
                <basic_string<i8>>::__Cr_data_const_40dc9(command_line.absl_op_index_usize_const_f35fb(i as usize)),
                <basic_string<i8>>::__Cr_size_const_a6eef(command_line.absl_op_index_usize_const_f35fb(i as usize)),
            );
            i = i.wrapping_add(1);
        }
        *vector_i8_ptr::op_index(argv, argc) = std::ptr::null_mut::<i8>();
        let mut envp = vector_i8_ptr::new();
        let _envp = rt::guard(&raw mut envp);
        if __optional_storage_base_380b::__Cr_has_value_const_c7ad7(&raw const (*environment).base.base.base.base.base)
        {
            let envc =
                container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_string>::size(__Cr_optional_695cf::<
                    flat_hash_map_string_string_e516,
                    __optional_move_base_0a2f,
                >::__Cr_op_arrow_const_f305d(
                    environment
                )
                    as *const container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_string>);
            vector_i8_ptr::__Cr_resize_usize_7584b(&raw mut envp, envc.wrapping_add(1));
            let mut i: i32 = 0;
            let range_1 = __Cr_optional_695cf::<flat_hash_map_string_string_e516, __optional_move_base_0a2f>::__Cr_op_deref_const_09ebd(environment);
            let mut begin_1 = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_string>::begin_const::<
                map_slot_type_string_string,
            >(
                range_1 as *const container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_string>,
            );
            let end_1 = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_string>::end_const::<
                map_slot_type_string_string,
            >(
                range_1 as *const container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_string>
            );
            while container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
                FlatHashMapPolicy_string_string,
                map_slot_type_string_string,
            >(&raw const begin_1, &raw const end_1)
            {
                let parts = container_internal_raw_hash_set_const_iterator_3b3d9::<
                    FlatHashMapPolicy_string_string,
                    map_slot_type_string_string,
                >::container_internal_op_deref_const_bf147(&raw const begin_1);
                let key = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
                let value = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
                {
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_1, basic_string<i8>);
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                        t_1.p(),
                        {
                            t_3 = AlphaNum::new_allocator_i8(key);
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new(c"=".as_ptr());
                            &raw const t_4
                        },
                        {
                            t_5 = AlphaNum::new_allocator_i8(value);
                            &raw const t_5
                        },
                    );
                    *vector_i8_ptr::op_index(&raw mut envp, {
                        let v_2 = i;
                        i = v_2.wrapping_add(1);
                        v_2
                    } as usize) = strdup(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()));
                }
                container_internal_raw_hash_set_const_iterator_3b3d9::<
                    FlatHashMapPolicy_string_string,
                    map_slot_type_string_string,
                >::op_inc(&raw mut begin_1);
            }
            *vector_i8_ptr::op_index(&raw mut envp, envc) = std::ptr::null_mut::<i8>();
        }
        let mut child_pid: i32 = 0;
        let mut err = posix_spawnp(
            &raw mut child_pid,
            *vector_i8_ptr::op_index(argv, 0),
            &raw const actions,
            std::ptr::null::<posix_spawnattr_t>(),
            vector_i8_ptr::data(argv),
            if __optional_storage_base_380b::__Cr_has_value_const_c7ad7(
                &raw const (*environment).base.base.base.base.base,
            ) {
                vector_i8_ptr::data(&raw mut envp)
            } else {
                *environ.p()
            },
        );
        {
            rt::temp!(t_6, LogMessageFatal);
            if err != 0 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_6.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    193,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<28>(
                    WithPerror(LogMessage::InternalStream(t_6.live() as *mut LogMessage)),
                    c"Cannot spawn child process.".as_ptr() as *const [i8; 28],
                ));
            }
        }
        // Free up the used parameters.
        for p in rt::values(vector_i8_ptr::begin(argv).__i_, vector_i8_ptr::end(argv).__i_) {
            rt::free(p as *mut rt::c_void);
        }
        for p in rt::values(vector_i8_ptr::begin(&raw mut envp).__i_, vector_i8_ptr::end(&raw mut envp).__i_) {
            rt::free(p as *mut rt::c_void);
        }
        err = posix_spawn_file_actions_destroy(&raw mut actions);
        {
            rt::temp!(t_7, LogMessageFatal);
            if err != 0 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_7.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                    200,
                    c"err == 0".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<29>(
                    WithPerror(LogMessage::InternalStream(t_7.live() as *mut LogMessage)),
                    c"Cannot destroy file actions.".as_ptr() as *const [i8; 29],
                ));
            }
        }
        child_pid
    }
}

pub unsafe fn ShouldRetry(e: i32) -> bool { e == 4 || e == 11 || e == 11 }

impl SubProcess {
    pub unsafe fn ReadChildOutput(
        this: *mut Self,
        mut on_stdout_output: absl_FunctionRef_fn_f1771,
        mut on_stderr_output: absl_FunctionRef_fn_f1771,
    ) {
        // Set up poll()-ing the pipes.
        let fd_count: i32 = 2;
        let mut pfd = rt::room!([pollfd; 2]);
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = Self::kStdOutIdx;
            *(&raw mut t_1 as *mut i32).add(1) = Self::kStdErrIdx;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for channel in rt::values(range_1.begin(), range_1.end()) {
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd =
                    *(&raw mut (*this).parent_pipe_ as *mut i32).offset(channel as isize);
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).events = 1;
                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).revents = 0;
            }
        }
        // Loop reading stdout and stderr from the child process.
        let mut fd_remain = fd_count;
        rt::local!(buf, [i8; 4096]);
        while fd_remain > 0 {
            let ret_ = poll(&raw mut pfd as *mut pollfd, fd_count as usize, -1);
            if ret_ == -1 && !ShouldRetry(*__errno_location()) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        228,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<14>(
                        WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                        c"Cannot poll()".as_ptr() as *const [i8; 14],
                    ));
                }
            } else if ret_ == 0 {
                {
                    rt::temp!(t_3, LogMessageFatal);
                    ctor_i8_ptr_i32(
                        t_3.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        230,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<19>(
                        WithPerror(LogMessage::InternalStream(t_3.live() as *mut LogMessage)),
                        c"Impossible timeout".as_ptr() as *const [i8; 19],
                    ));
                }
            } else if ret_ > 0 {
                {
                    let mut t_4 = rt::room!([i32; 2]);
                    *(&raw mut t_4 as *mut i32) = Self::kStdOutIdx;
                    *(&raw mut t_4 as *mut i32).add(1) = Self::kStdErrIdx;
                    let range_2 = initializer_list::<i32> { __begin_: &raw mut t_4 as *const i32, __size_: 2 };
                    for channel in rt::values(range_2.begin(), range_2.end()) {
                        // According to the poll() spec, use -1 for ignored entries.
                        if (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd == -1 {
                            continue;
                        }
                        if ((*(&raw mut pfd as *mut pollfd).offset(channel as isize)).revents as i32 & (1 | 0x010)) != 0
                        {
                            let n = read(
                                (*(&raw mut pfd as *mut pollfd).offset(channel as isize)).fd,
                                buf as *mut rt::c_void,
                                size_of::<[i8; 4096]>(),
                            );
                            if n > 0 {
                                let on_output = *if channel == Self::kStdOutIdx {
                                    &raw mut on_stdout_output
                                } else {
                                    &raw mut on_stderr_output
                                };
                                on_output.absl_call_T_const_05d7b(basic_string_view::<i8, char_traits_i8>::new_T(
                                    buf as *const i8,
                                    n as usize,
                                ));
                            } else if n == 0 || !ShouldRetry(*__errno_location()) {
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

pub unsafe fn Wait(pid: i32) -> i32 {
    let mut status: i32 = 0;
    loop {
        let ret_ = waitpid(pid, &raw mut status, 0);
        if !(ret_ == -1 && ShouldRetry(*__errno_location())) {
            if ret_ == pid && ((status & 0x7f) == 0 || (status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                {
                    rt::temp!(t_1, LogMessageFatal);
                    ctor_i8_ptr_i32(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        267,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<13>(
                        WithPerror(LogMessage::InternalStream(t_1.live() as *mut LogMessage)),
                        c"wait() error".as_ptr() as *const [i8; 13],
                    ));
                }
            }
        }
    }
}

/// TODO(lszekeres): Consider optimizing this further by eliminating polling.
/// Could potentially be done using pselect() to wait for SIGCHLD with a timeout.
/// I.e., by setting all args to null, except timeout with a sigmask for SIGCHLD.
pub unsafe fn WaitWithStopChecker(pid: i32, should_stop: FunctionRef<unsafe fn(usize) -> bool>) -> i32 {
    let mut status: i32 = 0;
    let sleep_duration = Duration { rep_hi_: Duration_HiRep { lo_: 0, hi_: 0 }, rep_lo_: 400000000 };
    loop {
        let ret_ = waitpid(pid, &raw mut status, 1);
        if !(ret_ == -1 && ShouldRetry(*__errno_location())) {
            if ret_ == 0 {
                // Still running.
                if should_stop.call() {
                    {
                        rt::temp!(t_1, LogMessageFatal);
                        if kill(pid, 15) != 0 {
                            ctor_i8_ptr_i32_i8_ptr(
                                t_1.p(),
                                c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                                284,
                                c"kill(pid, 15) == 0".as_ptr(),
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<14>(
                                WithPerror(LogMessage::InternalStream(t_1.live() as *mut LogMessage)),
                                c"Cannot kill()".as_ptr() as *const [i8; 14],
                            ));
                        }
                    }
                    return Wait(pid);
                } else {
                    SleepFor(sleep_duration);
                    continue;
                }
            } else if ret_ == pid && ((status & 0x7f) == 0 || (status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0) {
                return status;
            } else {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/subprocess.cc".as_ptr(),
                        293,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<14>(
                        WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                        c"wait() error.".as_ptr() as *const [i8; 14],
                    ));
                }
            }
        }
    }
}

impl SubProcess {
    pub unsafe fn Run(
        this: *mut Self,
        command_line: Span<basic_string<i8>>,
        on_stdout_output: absl_FunctionRef_fn_f1771,
        on_stderr_output: absl_FunctionRef_fn_f1771,
        mut should_stop: FunctionRef<unsafe fn(usize) -> bool>,
        environment: *const __Cr_optional_695cf<flat_hash_map_string_string_e516, __optional_move_base_0a2f>,
    ) -> TerminationStatus {
        Self::CreatePipes(this);
        let mut child_pid = Self::StartChild(this, command_line, environment);
        Self::CloseChildPipes(this);
        let mut status = rt::room!(future_i32);
        async__fn_i32_ref_FunctionRef_fn_ref(
            &raw mut status,
            launch_::async_,
            &mut Some(WaitWithStopChecker as unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32),
            &raw mut child_pid,
            &raw mut should_stop,
        );
        let _status = rt::guard(&raw mut status);
        Self::ReadChildOutput(this, on_stdout_output, on_stderr_output);
        Self::CloseParentPipes(this);
        {
            rt::local!(v_1, TerminationStatus);
            TerminationStatus::ctor(v_1, future_i32::get(&raw mut status));
            *v_1
        }
    }
}

/// Runs `command_line` in a subprocess and passes through its stdout/stderr to
/// `on_stdout_output` and `on_stderr_output` callbacks. Environment variables
/// can be set via `environment` if it is not std::nullopt, otherwise environment
/// will be inherited from the current process (`environ`). If the optional
/// `should_stop` callback is provided, it will be periodically called: process
/// would be terminated when it returns true.
pub unsafe fn RunCommandWithCallbacks(
    command_line: Span<basic_string<i8>>,
    on_stdout_output: absl_FunctionRef_fn_f1771,
    on_stderr_output: absl_FunctionRef_fn_f1771,
    should_stop: FunctionRef<unsafe fn(usize) -> bool>,
    environment: *const __Cr_optional_695cf<flat_hash_map_string_string_e516, __optional_move_base_0a2f>,
) -> TerminationStatus {
    let mut proc = rt::room!(SubProcess);
    SubProcess::Run(&raw mut proc, command_line, on_stdout_output, on_stderr_output, should_stop, environment)
}

/// Runs `command_line` in a subprocess and returns the run results that captures
/// the stdout/stderr as strings. Environment variables
/// can be set via `environment` if it is not std::nullopt, otherwise environment
/// will be inherited from the current process (`environ`). `environment`. If
/// optional `timeout` is provided, the process is terminated after the given
/// timeout. The timeout will be rounded up to seconds.
pub unsafe fn RunCommand(
    ret: *mut RunResults,
    command_line: Span<basic_string<i8>>,
    environment: *const __Cr_optional_695cf<flat_hash_map_string_string_e516, __optional_move_base_0a2f>,
    timeout: Duration,
) {
    let wait_until = op_add(Now(), timeout);
    rt::local!(stdout_str, basic_string<i8>);
    <basic_string<i8>>::ctor(stdout_str);
    let _stdout_str = rt::guard(stdout_str);
    rt::local!(stderr_str, basic_string<i8>);
    <basic_string<i8>>::ctor(stderr_str);
    let _stderr_str = rt::guard(stderr_str);
    let status = RunCommandWithCallbacks(
        command_line,
        absl_FunctionRef_fn_f1771::absl_new_Lambda_void_Lambda_ref_111_243d6(&mut RunCommand_Lambda_351 { stdout_str }),
        absl_FunctionRef_fn_f1771::absl_new_Lambda_void_Lambda_ref_111_55f48(&mut RunCommand_Lambda_352 { stderr_str }),
        FunctionRef::<unsafe fn(usize) -> bool>::absl_new_Lambda_void_Lambda_ref_111_1d076(
            &mut RunCommand_Lambda_353 { wait_until },
        ),
        environment,
    );
    (*ret).status = status;
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).stdout_output, stdout_str);
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).stderr_output, stderr_str);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommand_Lambda_351 {
    pub stdout_str: *mut basic_string<i8>,
}

impl RunCommand_Lambda_351 {
    #[inline]
    pub unsafe fn call(this: *const Self, output: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::append_string_view_0((*this).stdout_str, output);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommand_Lambda_352 {
    pub stderr_str: *mut basic_string<i8>,
}

impl RunCommand_Lambda_352 {
    #[inline]
    pub unsafe fn call(this: *const Self, output: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::append_string_view_0((*this).stderr_str, output);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCommand_Lambda_353 {
    pub wait_until: Time,
}

impl RunCommand_Lambda_353 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { op_gt(Now(), (*this).wait_until) }
}

pub type ExitCodeT = i32;

pub type SignalT = i32;

/// Represents the termination status of a process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminationStatus {
    /// The raw status.
    pub status_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunResults {
    /// Termination status.
    pub status: TerminationStatus,
    /// Contents of stdout.
    pub stdout_output: basic_string<i8>,
    /// Contents of stderr.
    pub stderr_output: basic_string<i8>,
}

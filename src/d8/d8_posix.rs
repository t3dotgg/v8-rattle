// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-posix.cc

use crate::imports::{
    __errno_location, chdir, close, connect, dup2, execvp, exit, fcntl_c695b, fork, gettimeofday, kill, mkdir, pipe,
    recv, rmdir, select_i32, send, setenv, socket, stderr, strerror, umask, unsetenv, usleep, waitid, waitpid, write,
};
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Boolean, Integer, String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_UniqueArray_i8;
use crate::lib::netinet::in_::sockaddr_in;
use crate::lib::string::{string, strrchr_i8_ptr_i32_53531};
use crate::lib::x86_64_linux_gnu::bits::byteswap::{__bswap_16, __bswap_32};
use crate::lib::x86_64_linux_gnu::bits::siginfo_consts::{CLD_EXITED, CLD_KILLED};
use crate::lib::x86_64_linux_gnu::bits::socket::sockaddr;
use crate::lib::x86_64_linux_gnu::bits::socket_type::SOCK_STREAM;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::bits::waitflags::P_PID;
use crate::lib::x86_64_linux_gnu::sys::select::fd_set;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::unique_array::UniqueArray;
use crate::src::d8::d8::{
    SafeUtf8Value, Shell, ShellOptions_DisallowReassignment, Shell_options, ThrowError_Local_String_,
    ThrowError_i8_array_ref,
};

/// If the buffer ends in the middle of a UTF-8 sequence then we return
/// the length of the string up to but not including the incomplete UTF-8
/// sequence.  If the buffer ends with a valid UTF-8 sequence then we
/// return the whole buffer.
pub unsafe fn LengthWithoutIncompleteUtf8(buffer: *mut i8, len: i32) -> i32 {
    let mut answer = len;
    // 1-byte encoding.
    // 2-byte encoding.
    // 3-byte encoding.
    // 4-byte encoding.
    // Subsequent bytes of a multi-byte encoding.
    let mut multi_byte_bytes_seen: i32 = 0;
    while answer > 0 {
        let c = *buffer.offset(answer.wrapping_sub(1) as isize) as i32;
        // Ends in valid single-byte sequence?
        if (c & LengthWithoutIncompleteUtf8_kUtf8SingleByteMask) == LengthWithoutIncompleteUtf8_kUtf8SingleByteValue {
            return answer;
        }
        // Ends in one or more subsequent bytes of a multi-byte value?
        if (c & LengthWithoutIncompleteUtf8_kMultiByteMask) == LengthWithoutIncompleteUtf8_kMultiByteValue {
            multi_byte_bytes_seen = multi_byte_bytes_seen.wrapping_add(1);
            answer = answer.wrapping_sub(1);
        } else if (c & LengthWithoutIncompleteUtf8_kUtf8TwoByteMask) == LengthWithoutIncompleteUtf8_kUtf8TwoByteValue {
            if multi_byte_bytes_seen >= 1 {
                return answer.wrapping_add(2);
            }
            return answer.wrapping_sub(1);
        } else if (c & LengthWithoutIncompleteUtf8_kUtf8ThreeByteMask)
            == LengthWithoutIncompleteUtf8_kUtf8ThreeByteValue
        {
            if multi_byte_bytes_seen >= 2 {
                return answer.wrapping_add(3);
            }
            return answer.wrapping_sub(1);
        } else if (c & LengthWithoutIncompleteUtf8_kUtf8FourByteMask) == LengthWithoutIncompleteUtf8_kUtf8FourByteValue
        {
            if multi_byte_bytes_seen >= 3 {
                return answer.wrapping_add(4);
            }
            return answer.wrapping_sub(1);
        } else {
            // Malformed UTF-8.
            return answer;
        }
    }
    0
}

/// 1-byte encoding.
pub const LengthWithoutIncompleteUtf8_kUtf8SingleByteMask: i32 = 0x80;

pub const LengthWithoutIncompleteUtf8_kUtf8SingleByteValue: i32 = 0;

/// 2-byte encoding.
pub const LengthWithoutIncompleteUtf8_kUtf8TwoByteMask: i32 = 0xE0;

pub const LengthWithoutIncompleteUtf8_kUtf8TwoByteValue: i32 = 0xC0;

/// 3-byte encoding.
pub const LengthWithoutIncompleteUtf8_kUtf8ThreeByteMask: i32 = 0xF0;

pub const LengthWithoutIncompleteUtf8_kUtf8ThreeByteValue: i32 = 0xE0;

/// 4-byte encoding.
pub const LengthWithoutIncompleteUtf8_kUtf8FourByteMask: i32 = 0xF8;

pub const LengthWithoutIncompleteUtf8_kUtf8FourByteValue: i32 = 0xF0;

/// Subsequent bytes of a multi-byte encoding.
pub const LengthWithoutIncompleteUtf8_kMultiByteMask: i32 = 0xC0;

pub const LengthWithoutIncompleteUtf8_kMultiByteValue: i32 = 0x80;

/// Suspends the thread until there is data available from the child process.
/// Returns false on timeout, true on data ready.
pub unsafe fn WaitOnFD(fd: i32, mut read_timeout: i32, total_timeout: i32, start_time: *const timeval) -> bool {
    rt::local!(readfds, fd_set);
    rt::local!(writefds, fd_set);
    rt::local!(exceptfds, fd_set);
    let mut timeout = rt::room!(timeval);
    let mut gone: i32 = 0;
    if total_timeout != -1 {
        let mut time_now = rt::room!(timeval);
        gettimeofday(&raw mut time_now, std::ptr::null_mut::<rt::c_void>());
        let seconds = time_now.tv_sec.wrapping_sub((*start_time).tv_sec);
        gone =
            seconds.wrapping_mul(1000).wrapping_add(time_now.tv_usec.wrapping_sub((*start_time).tv_usec) / 1000) as i32;
        if gone >= total_timeout {
            return false;
        }
    }
    let words1 = &raw mut (*readfds).fds_bits[0] as *mut u64;
    let count2 = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words1, 0u64, count2);
    let d0: i32 = 0;
    let d1 = words1.add(count2) as usize as i32;
    let words3 = &raw mut (*writefds).fds_bits[0] as *mut u64;
    let count4 = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words3, 0u64, count4);
    let d0_2: i32 = 0;
    let d1_2 = words3.add(count4) as usize as i32;
    let words5 = &raw mut (*exceptfds).fds_bits[0] as *mut u64;
    let count6 = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words5, 0u64, count6);
    let d0_3: i32 = 0;
    let d1_3 = words5.add(count6) as usize as i32;
    *(&raw mut (*readfds).fds_bits as *mut isize).offset((fd / (8 * size_of::<isize>() as i32)) as isize) |=
        1usize.wrapping_shl((fd % (8 * size_of::<isize>() as i32)) as u32) as isize;
    *(&raw mut (*exceptfds).fds_bits as *mut isize).offset((fd / (8 * size_of::<isize>() as i32)) as isize) |=
        1usize.wrapping_shl((fd % (8 * size_of::<isize>() as i32)) as u32) as isize;
    if read_timeout == -1 || (total_timeout != -1 && total_timeout.wrapping_sub(gone) < read_timeout) {
        read_timeout = total_timeout.wrapping_sub(gone);
    }
    timeout.tv_usec = (read_timeout % 1000).wrapping_mul(1000) as isize;
    timeout.tv_sec = (read_timeout / 1000) as isize;
    let number_of_fds_ready = select_i32(
        fd.wrapping_add(1),
        readfds,
        writefds,
        exceptfds,
        if read_timeout != -1 { &raw mut timeout } else { std::ptr::null_mut::<timeval>() },
    );
    number_of_fds_ready == 1
}

/// Checks whether we ran out of time on the timeout.  Returns true if we ran out
/// of time, false if we still have time.
pub unsafe fn TimeIsOut(start_time: *const timeval, total_time: *const i32) -> bool {
    if *total_time == -1 {
        return false;
    }
    let mut time_now = rt::room!(timeval);
    gettimeofday(&raw mut time_now, std::ptr::null_mut::<rt::c_void>());
    // Careful about overflow.
    let seconds = time_now.tv_sec.wrapping_sub((*start_time).tv_sec) as i32;
    if seconds > 100 {
        if seconds.wrapping_mul(1000) > *total_time {
            return true;
        }
        return false;
    }
    let useconds = time_now.tv_usec.wrapping_sub((*start_time).tv_usec) as i32;
    if seconds.wrapping_mul(1000000).wrapping_add(useconds) > (*total_time).wrapping_mul(1000) {
        return true;
    }
    false
}

/// A utility class that does a non-hanging waitpid on the child process if we
/// bail out of the System() function early.  If you don't ever do a waitpid on
/// a subprocess then it turns into one of those annoying 'zombie processes'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZombieProtector {
    pub pid_: i32,
}

impl rt::Destroy for ZombieProtector {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZombieProtector) { ZombieProtector::dtor(this) }
}

impl ZombieProtector {
    #[inline]
    pub unsafe fn new(pid: i32) -> Self { Self { pid_: pid } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).pid_ != 0 {
            waitpid((*this).pid_, std::ptr::null_mut::<i32>(), 0);
        }
    }
}

/// A utility class that closes a file descriptor when it goes out of scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpenFDCloser {
    pub fd_: i32,
}

impl rt::Destroy for OpenFDCloser {
    #[inline(always)]
    unsafe fn destroy(this: *mut OpenFDCloser) { OpenFDCloser::dtor(this) }
}

impl OpenFDCloser {
    #[inline]
    pub unsafe fn new(fd: i32) -> Self { Self { fd_: fd } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { close((*this).fd_); }
}

/// A utility class that takes the array of command arguments and puts then in an
/// array of new[]ed UTF-8 C strings.  Deallocates them again when it goes out of
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecArgs {
    pub exec_args_: [*mut i8; (ExecArgs::kMaxArgs + 1) as usize],
}

impl rt::Destroy for ExecArgs {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecArgs) { ExecArgs::dtor(this) }
}

impl ExecArgs {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).exec_args_[0] = std::ptr::null_mut::<i8>(); }

    #[inline]
    pub unsafe fn Init(this: *mut Self, isolate: *mut Isolate, arg0: Local<Value>, command_args: Local<Array>) -> bool {
        rt::local!(prog, SafeUtf8Value);
        SafeUtf8Value::ctor(prog, isolate, arg0);
        let _prog = rt::guard(prog);
        if !SafeUtf8Value::to_bool(prog) {
            return false;
        }
        let len = SafeUtf8Value::length(prog).wrapping_add(3);
        let c_arg = rt::operator_new(rt::array_size::<i8>(len, 0)) as *mut i8;
        rt::snprintf(c_arg, len, c"%s".as_ptr(), rt::va!(SafeUtf8Value::op_deref(prog)));
        (*this).exec_args_[0] = c_arg;
        let mut i: i32 = 1;
        let mut j: u32 = 0;
        while j < Array::Length(Local::<Array>::op_arrow(&raw const command_args)) {
            {
                let mut arg = Local::<Value>::new();
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get_Local_Context_Local_Value(
                        Local::<Array>::op_arrow(&raw const command_args) as *mut Object,
                        Isolate::GetCurrentContext(isolate),
                        Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, j as i32)),
                    ),
                    &raw mut arg,
                ) {
                    *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
                    return false;
                }
                rt::local!(utf8_arg, SafeUtf8Value);
                SafeUtf8Value::ctor(utf8_arg, isolate, arg);
                let _utf8_arg = rt::guard(utf8_arg);
                if !SafeUtf8Value::to_bool(utf8_arg) {
                    *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>(); // Consistent state for destructor.
                    return false;
                }
                let len = SafeUtf8Value::length(utf8_arg).wrapping_add(1);
                let c_arg = rt::operator_new(rt::array_size::<i8>(len, 0)) as *mut i8;
                rt::snprintf(c_arg, len, c"%s".as_ptr(), rt::va!(SafeUtf8Value::op_deref(utf8_arg)));
                *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize) = c_arg;
            }
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
        *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
        true
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        for i in 0..Self::kMaxArgs {
            if (*(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize)).is_null() {
                return;
            }
            let p_1 = *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize);
            if !p_1.is_null() {
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            *(&raw mut (*this).exec_args_ as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
        }
    }

    pub const kMaxArgs: u32 = 1000;

    #[inline]
    pub unsafe fn arg_array(this: *const Self) -> *const *mut i8 { &raw const (*this).exec_args_ as *const *mut i8 }

    #[inline]
    pub unsafe fn arg0(this: *const Self) -> *const i8 { (*this).exec_args_[0] }
}

/// Gets the optional timeouts from the arguments to the system() call.
pub unsafe fn GetTimeouts(
    info: *const FunctionCallbackInfo<Value>,
    read_timeout: *mut i32,
    total_timeout: *mut i32,
) -> bool {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    if FunctionCallbackInfo::<Value>::Length(info) > 3 {
        if Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 3)))
        {
            *total_timeout = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 3)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            ThrowError_i8_array_ref::<36, 36>(
                isolate,
                c"system: Argument 4 must be a number".as_ptr() as *const [i8; 36],
            );
            return false;
        }
    }
    if FunctionCallbackInfo::<Value>::Length(info) > 2 {
        if Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 2)))
        {
            *read_timeout = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            ThrowError_i8_array_ref::<36, 36>(
                isolate,
                c"system: Argument 3 must be a number".as_ptr() as *const [i8; 36],
            );
            return false;
        }
    }
    true
}

pub unsafe fn v8_strerror(isolate: *mut Isolate, err: i32) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        strerror(err),
        new_string_type::kNormal,
        -1,
    ))
}

pub const kReadFD: i32 = 0;

pub const kWriteFD: i32 = 1;

/// This is run in the child process after fork() but before exec().  It normally
/// ends with the child process being replaced with the desired child program.
/// It only returns if an error occurred.
pub unsafe fn ExecSubprocess(exec_error_fds: *mut i32, stdout_fds: *mut i32, exec_args: *const ExecArgs) {
    close(*exec_error_fds.offset(kReadFD as isize)); // Don't need this in the child.
    close(*stdout_fds.offset(kReadFD as isize)); // Don't need this in the child.
    close(1); // Close stdout.
    dup2(*stdout_fds.offset(kWriteFD as isize), 1); // Dup pipe fd to stdout.
    close(*stdout_fds.offset(kWriteFD as isize)); // Don't need the original fd now.
    fcntl_c695b(*exec_error_fds.offset(kWriteFD as isize), 2, 1);
    execvp(ExecArgs::arg0(exec_args), ExecArgs::arg_array(exec_args));
    // Only get here if the exec failed.  Write errno to the parent to tell
    // them it went wrong.  If it went well the pipe is closed.
    let mut err = *__errno_location();
    let mut bytes_written: isize = 0;
    loop {
        bytes_written =
            write(*exec_error_fds.offset(kWriteFD as isize), &raw mut err as *const rt::c_void, size_of::<i32>());
        if !(bytes_written == -1 && *__errno_location() == 4) {
            break;
        }
    }
    // Return (and exit child process).
}

/// Runs in the parent process.  Checks that the child was able to exec (closing
/// the file desriptor), or reports an error if it failed.
pub unsafe fn ChildLaunchedOK(isolate: *mut Isolate, exec_error_fds: *mut i32) -> bool {
    let mut bytes_read: isize = 0;
    let mut err: i32 = 0;
    loop {
        bytes_read = read(*exec_error_fds.offset(kReadFD as isize), &raw mut err as *mut rt::c_void, size_of::<i32>());
        if !(bytes_read == -1 && *__errno_location() == 4) {
            break;
        }
    }
    if bytes_read != 0 {
        ThrowError_Local_String_(isolate, v8_strerror(isolate, err));
        return false;
    }
    true
}

/// Accumulates the output from the child in a string handle.  Returns true if it
/// succeeded or false if an exception was thrown.
pub unsafe fn GetStdout(
    isolate: *mut Isolate,
    child_fd: i32,
    start_time: *const timeval,
    read_timeout: i32,
    total_timeout: i32,
) -> Local<Value> {
    let mut accumulator = String_::Empty(isolate);
    let mut fullness: i32 = 0;
    rt::local!(buffer, [i8; GetStdout_kStdoutReadBufferSize as usize]);
    if fcntl_c695b(child_fd, 4, 0o4000) != 0 {
        return ThrowError_Local_String_(isolate, v8_strerror(isolate, *__errno_location()));
    }
    let mut bytes_read: i32 = 0;
    'outer: loop {
        'next: {
            bytes_read = read(
                child_fd,
                (buffer as *mut i8).offset(fullness as isize) as *mut rt::c_void,
                GetStdout_kStdoutReadBufferSize.wrapping_sub(fullness) as usize,
            ) as i32;
            if bytes_read == -1 {
                if *__errno_location() == 11 {
                    if !WaitOnFD(child_fd, read_timeout, total_timeout, start_time)
                        || TimeIsOut(start_time, &raw const total_timeout)
                    {
                        return ThrowError_i8_array_ref::<29, 29>(
                            isolate,
                            c"Timed out waiting for output".as_ptr() as *const [i8; 29],
                        );
                    }
                    break 'next;
                } else if *__errno_location() == 4 {
                    break 'next;
                } else {
                    break 'outer;
                }
            }
            if bytes_read.wrapping_add(fullness) > 0 {
                let length: i32 = if bytes_read == 0 {
                    bytes_read.wrapping_add(fullness)
                } else {
                    LengthWithoutIncompleteUtf8(buffer as *mut i8, bytes_read.wrapping_add(fullness))
                };
                let addition = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    buffer as *const i8,
                    new_string_type::kNormal,
                    length,
                ));
                accumulator = String_::Concat(isolate, accumulator, addition);
                if accumulator.base.base.IsEmpty() {
                    return ThrowError_i8_array_ref::<22, 22>(
                        isolate,
                        c"String limit exceeded".as_ptr() as *const [i8; 22],
                    );
                }
                fullness = bytes_read.wrapping_add(fullness).wrapping_sub(length);
                rt::memcpy(
                    buffer as *mut rt::c_void,
                    (buffer as *mut i8).offset(length as isize) as *const rt::c_void,
                    fullness as usize,
                );
            }
        }
        if bytes_read == 0 {
            break;
        }
    }
    Local::<Value>::new_T_373::<String_>(accumulator)
}

pub const GetStdout_kStdoutReadBufferSize: i32 = 4096;

/// Get exit status of child.
pub unsafe fn WaitForChild(
    isolate: *mut Isolate,
    pid: i32,
    child_waiter: *mut ZombieProtector,
    start_time: *const timeval,
    read_timeout: i32,
    total_timeout: i32,
) -> bool {
    rt::local!(child_info, siginfo_t);
    (*(*child_info)._sifields._kill()).si_pid = 0;
    let mut useconds: i32 = 1;
    // Wait for child to exit.
    while (*(*child_info)._sifields._kill()).si_pid == 0 {
        waitid(P_PID, pid as u32, child_info, 4 | 1 | 0x01000000);
        usleep(useconds as u32);
        if useconds < 1000000 {
            useconds <<= 1;
        }
        if (read_timeout != -1 && useconds / 1000 > read_timeout) || TimeIsOut(start_time, &raw const total_timeout) {
            ThrowError_i8_array_ref::<43, 43>(
                isolate,
                c"Timed out waiting for process to terminate".as_ptr() as *const [i8; 43],
            );
            kill(pid, 2);
            return false;
        }
    }
    if (*child_info).si_code == CLD_KILLED as i32 {
        rt::local!(message, [i8; 999]);
        rt::snprintf(
            message as *mut i8,
            size_of::<[i8; 999]>(),
            c"Child killed by signal %d".as_ptr(),
            rt::va!((*(*child_info)._sifields._sigchld()).si_status),
        );
        ThrowError_i8_array_ref::<999, 999>(isolate, message);
        return false;
    }
    if (*child_info).si_code == CLD_EXITED as i32 && (*(*child_info)._sifields._sigchld()).si_status != 0 {
        rt::local!(message, [i8; 999]);
        rt::snprintf(
            message as *mut i8,
            size_of::<[i8; 999]>(),
            c"Child exited with status %d".as_ptr(),
            rt::va!((*(*child_info)._sifields._sigchld()).si_status),
        );
        ThrowError_i8_array_ref::<999, 999>(isolate, message);
        return false;
    }
    true
}

impl Shell {
    /// The OS object on the global object contains methods for performing
    /// operating system calls:
    ///
    /// os.system("program_name", ["arg1", "arg2", ...], timeout1, timeout2) will
    /// run the command, passing the arguments to the program.  The standard output
    /// of the program will be picked up and returned as a multiline string.  If
    /// timeout1 is present then it should be a number.  -1 indicates no timeout
    /// and a positive number is used as a timeout in milliseconds that limits the
    /// time spent waiting between receiving output characters from the program.
    /// timeout2, if present, should be a number indicating the limit in
    /// milliseconds on the total running time of the program.  Exceptions are
    /// thrown on timeouts or other errors or if the exit status of the program
    /// indicates an error.
    /// Implementation of the system() function (see d8.h for details).
    pub unsafe fn System(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut read_timeout: i32 = -1;
        let mut total_timeout: i32 = -1;
        if !GetTimeouts(info, &raw mut read_timeout, &raw mut total_timeout) {
            return;
        }
        let command_args: Local<Array> = if FunctionCallbackInfo::<Value>::Length(info) > 1 {
            if !Value::IsArray(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            {
                ThrowError_i8_array_ref::<36, 36>(
                    isolate,
                    c"system: Argument 2 must be an array".as_ptr() as *const [i8; 36],
                );
                return;
            }
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<Array>()
        } else {
            Array::New(isolate, 0)
        };
        if Array::Length(Local::<Array>::op_arrow(&raw const command_args)) > ExecArgs::kMaxArgs {
            ThrowError_i8_array_ref::<31, 31>(isolate, c"Too many arguments to system()".as_ptr() as *const [i8; 31]);
            return;
        }
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            ThrowError_i8_array_ref::<30, 30>(isolate, c"Too few arguments to system()".as_ptr() as *const [i8; 30]);
            return;
        }
        let mut start_time = rt::room!(timeval);
        gettimeofday(&raw mut start_time, std::ptr::null_mut::<rt::c_void>());
        rt::local!(exec_args, ExecArgs);
        ExecArgs::ctor(exec_args);
        let _exec_args = rt::guard(exec_args);
        if !ExecArgs::Init(
            exec_args,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
            command_args,
        ) {
            return;
        }
        let mut exec_error_fds = rt::room!([i32; 2]);
        let mut stdout_fds = rt::room!([i32; 2]);
        if pipe(&raw mut exec_error_fds as *mut i32) != 0 {
            ThrowError_i8_array_ref::<21, 21>(isolate, c"pipe syscall failed.".as_ptr() as *const [i8; 21]);
            return;
        }
        if pipe(&raw mut stdout_fds as *mut i32) != 0 {
            ThrowError_i8_array_ref::<21, 21>(isolate, c"pipe syscall failed.".as_ptr() as *const [i8; 21]);
            return;
        }
        let pid = fork();
        if pid == 0 {
            // Child process.
            ExecSubprocess(&raw mut exec_error_fds as *mut i32, &raw mut stdout_fds as *mut i32, exec_args);
            exit(1);
        }
        // Parent process.  Ensure that we clean up if we exit this function early.
        let mut child_waiter = ZombieProtector::new(pid);
        let _child_waiter = rt::guard(&raw mut child_waiter);
        close(exec_error_fds[1]);
        close(stdout_fds[1]);
        let _error_read_closer = rt::scoped(OpenFDCloser::new(exec_error_fds[0]));
        let _stdout_read_closer = rt::scoped(OpenFDCloser::new(stdout_fds[0]));
        if !ChildLaunchedOK(isolate, &raw mut exec_error_fds as *mut i32) {
            return;
        }
        let accumulator = GetStdout(isolate, stdout_fds[0], &raw const start_time, read_timeout, total_timeout);
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const accumulator)) {
            kill(pid, 2); // On timeout, kill the subprocess.
            ReturnValue::<Value>::Set_T::<Value>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                accumulator,
            );
            return;
        }
        if !WaitForChild(isolate, pid, &raw mut child_waiter, &raw const start_time, read_timeout, total_timeout) {
            return;
        }
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            accumulator,
        );
    }

    /// os.umask(alue) calls the umask system call and returns the old umask.
    pub unsafe fn SetUMask(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) != 1 {
            ThrowError_i8_array_ref::<27, 27>(isolate, c"umask() takes one argument".as_ptr() as *const [i8; 27]);
            return;
        }
        if Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            let previous = umask(Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            )) as u32) as i32;
            ReturnValue::<Value>::Set_i32(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                previous,
            );
        } else {
            ThrowError_i8_array_ref::<33, 33>(isolate, c"umask() argument must be numeric".as_ptr() as *const [i8; 33]);
        }
    }
}

pub unsafe fn CheckItsADirectory(isolate: *mut Isolate, directory: *mut i8) -> bool {
    rt::local!(stat_buf, stat);
    let stat_result = crate::lib::x86_64_linux_gnu::sys::stat::stat(directory, stat_buf);
    if stat_result != 0 {
        ThrowError_Local_String_(isolate, v8_strerror(isolate, *__errno_location()));
        return false;
    }
    if ((*stat_buf).st_mode & 0o040000) != 0 {
        return true;
    }
    ThrowError_Local_String_(isolate, v8_strerror(isolate, 17));
    false
}

/// Returns true for success.  Creates intermediate directories as needed.  No
/// error if the directory exists already.
pub unsafe fn mkdirp(isolate: *mut Isolate, directory: *mut i8, mask: u32) -> bool {
    let mut result = mkdir(directory, mask);
    if result == 0 {
        return true;
    }
    if *__errno_location() == 17 {
        CheckItsADirectory(isolate, directory)
    } else if *__errno_location() == 2 {
        // Intermediate path element is missing.
        let last_slash = strrchr_i8_ptr_i32_53531(directory, b'/' as i32);
        if last_slash.is_null() {
            ThrowError_Local_String_(isolate, v8_strerror(isolate, *__errno_location()));
            return false;
        }
        *last_slash = 0;
        if !mkdirp(isolate, directory, mask) {
            return false;
        }
        *last_slash = b'/' as i8;
        result = mkdir(directory, mask);
        if result == 0 {
            return true;
        }
        if *__errno_location() == 17 {
            return CheckItsADirectory(isolate, directory);
        }
        ThrowError_Local_String_(isolate, v8_strerror(isolate, *__errno_location()));
        false
    } else {
        ThrowError_Local_String_(isolate, v8_strerror(isolate, *__errno_location()));
        false
    }
}

impl Shell {
    /// os.mkdirp(name, mask) creates a directory.  The mask (if present) is anded
    /// with the current umask.  Intermediate directories are created if necessary.
    /// An exception is not thrown if the directory already exists.  Analogous to
    /// the "mkdir -p" command.
    pub unsafe fn MakeDirectory(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let mut mask: u32 = 0o777;
        if FunctionCallbackInfo::<Value>::Length(info) == 2 {
            if Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            {
                mask = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                )) as u32;
            } else {
                ThrowError_i8_array_ref::<41, 41>(
                    isolate,
                    c"mkdirp() second argument must be numeric".as_ptr() as *const [i8; 41],
                );
                return;
            }
        } else if FunctionCallbackInfo::<Value>::Length(info) != 1 {
            ThrowError_i8_array_ref::<36, 36>(
                isolate,
                c"mkdirp() takes one or two arguments".as_ptr() as *const [i8; 36],
            );
            return;
        }
        rt::local!(directory, SafeUtf8Value);
        SafeUtf8Value::ctor(
            directory,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        );
        let _directory = rt::guard(directory);
        if !SafeUtf8Value::to_bool(directory) {
            return;
        }
        mkdirp(isolate, SafeUtf8Value::op_deref(directory), mask);
    }

    pub unsafe fn RemoveDirectory(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) != 1 {
            ThrowError_i8_array_ref::<28, 28>(isolate, c"rmdir() takes one arguments".as_ptr() as *const [i8; 28]);
            return;
        }
        rt::local!(directory, SafeUtf8Value);
        SafeUtf8Value::ctor(
            directory,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        );
        let _directory = rt::guard(directory);
        if !SafeUtf8Value::to_bool(directory) {
            return;
        }
        rmdir(SafeUtf8Value::op_deref(directory));
    }

    /// os.setenv(variable, value) sets an environment variable.  Repeated calls to
    /// this method leak memory due to the API of setenv in the standard C library.
    pub unsafe fn SetEnvironment(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            ThrowError_i8_array_ref::<29, 29>(isolate, c"setenv() takes two arguments".as_ptr() as *const [i8; 29]);
            return;
        }
        rt::local!(var, SafeUtf8Value);
        SafeUtf8Value::ctor(
            var,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        );
        let _var = rt::guard(var);
        if !SafeUtf8Value::to_bool(var) {
            return;
        }
        rt::local!(value, SafeUtf8Value);
        SafeUtf8Value::ctor(
            value,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1),
        );
        let _value = rt::guard(value);
        if !SafeUtf8Value::to_bool(value) {
            return;
        }
        setenv(SafeUtf8Value::op_deref(var), SafeUtf8Value::op_deref(value), 1);
    }

    pub unsafe fn UnsetEnvironment(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) != 1 {
            ThrowError_i8_array_ref::<30, 30>(isolate, c"unsetenv() takes one argument".as_ptr() as *const [i8; 30]);
            return;
        }
        rt::local!(var, SafeUtf8Value);
        SafeUtf8Value::ctor(
            var,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        );
        let _var = rt::guard(var);
        if !SafeUtf8Value::to_bool(var) {
            return;
        }
        unsetenv(SafeUtf8Value::op_deref(var));
    }

    pub unsafe fn ReadCharsFromTcpPort(ret: *mut optional_UniqueArray_i8, name: *const i8) {
        let sockfd = socket(2, SOCK_STREAM as i32, 0);
        if sockfd < 0 {
            rt::fprintf(*stderr.p(), c"Failed to create IPv4 socket\n".as_ptr(), rt::va!());
            *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        // Create an address for localhost:PORT where PORT is specified by the shell
        // option --read-from-tcp-port.
        rt::local!(serv_addr, sockaddr_in);
        rt::memset_inline(serv_addr as *mut rt::c_void, 0i32, size_of::<sockaddr_in>());
        (*serv_addr).sin_family = 2;
        (*serv_addr).sin_addr.s_addr = __bswap_32(0x7f000001);
        (*serv_addr).sin_port = __bswap_16(ShellOptions_DisallowReassignment::<i32, false>::to_i32(
            &raw const (*Shell_options.p()).read_from_tcp_port,
        ) as u16);
        if connect(sockfd, serv_addr as *const sockaddr, size_of::<sockaddr_in>() as u32) < 0 {
            rt::fprintf(
                *stderr.p(),
                c"Failed to connect to localhost:%d\n".as_ptr(),
                rt::va!(ShellOptions_DisallowReassignment::<i32, false>::get(
                    &raw const (*Shell_options.p()).read_from_tcp_port
                )),
            );
            close(sockfd);
            *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        // The file server follows the simple protocol for requesting and receiving
        // a file with a given filename:
        //
        //   REQUEST client -> server: {filename}"\0"
        //   RESPONSE server -> client: {4-byte file-length}{file contents}
        //
        // i.e. the request sends the filename with a null terminator, and response
        // sends the file contents by sending the length (as a 4-byte big-endian
        // value) and the contents.

        // If the file length is <0, there was an error sending the file, and the
        // rest of the response is undefined (and may, in the future, contain an error
        // message). The socket should be closed to avoid trying to interpret the
        // undefined data.

        // REQUEST
        // Send the filename.
        let mut sent_len: usize = 0;
        let name_len: usize = rt::strlen(name).wrapping_add(1); // Includes the null terminator
        while sent_len < name_len {
            let sent_now = send(sockfd, name.add(sent_len) as *const rt::c_void, name_len.wrapping_sub(sent_len), 0);
            if sent_now < 0 {
                rt::fprintf(
                    *stderr.p(),
                    c"Failed to send %s to localhost:%d\n".as_ptr(),
                    rt::va!(
                        name,
                        ShellOptions_DisallowReassignment::<i32, false>::get(
                            &raw const (*Shell_options.p()).read_from_tcp_port
                        )
                    ),
                );
                close(sockfd);
                *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            sent_len = sent_len.wrapping_add(sent_now as usize);
        }
        // RESPONSE
        // Receive the file.
        // First, read the (zero-terminated) file length.
        let mut big_endian_file_length: u32 = 0;
        let mut received = recv(sockfd, &raw mut big_endian_file_length as *mut rt::c_void, 4, 0);
        // We need those 4 bytes to read off the file length.
        if received < 4 {
            rt::fprintf(
                *stderr.p(),
                c"Failed to receive %s's length from localhost:%d\n".as_ptr(),
                rt::va!(
                    name,
                    ShellOptions_DisallowReassignment::<i32, false>::get(
                        &raw const (*Shell_options.p()).read_from_tcp_port
                    )
                ),
            );
            close(sockfd);
            *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        // Reinterpretet the received file length as a signed big-endian integer.
        let file_length = base_bit_cast_T_144_2b5b3::<u32, i32>(&__bswap_32(big_endian_file_length));
        if file_length < 0 {
            rt::fprintf(
                *stderr.p(),
                c"Received length %d for %s from localhost:%d\n".as_ptr(),
                rt::va!(
                    file_length,
                    name,
                    ShellOptions_DisallowReassignment::<i32, false>::get(
                        &raw const (*Shell_options.p()).read_from_tcp_port
                    )
                ),
            );
            close(sockfd);
            *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        // Allocate the output array.
        let mut chars = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut chars, file_length as usize);
        let _chars = rt::guard(&raw mut chars);
        // Now keep receiving and copying until the whole file is received.
        let mut total_received: isize = 0;
        while total_received < file_length as isize {
            received = recv(
                sockfd,
                UniqueArray::<i8, *mut i8>::data(&raw const chars).offset(total_received) as *mut rt::c_void,
                (file_length as isize).wrapping_sub(total_received) as usize,
                0,
            );
            if received < 0 {
                rt::fprintf(
                    *stderr.p(),
                    c"Failed to receive %s from localhost:%d\n".as_ptr(),
                    rt::va!(
                        name,
                        ShellOptions_DisallowReassignment::<i32, false>::get(
                            &raw const (*Shell_options.p()).read_from_tcp_port
                        )
                    ),
                );
                close(sockfd);
                *ret = optional_UniqueArray_i8::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            total_received = total_received.wrapping_add(received);
        }
        close(sockfd);
        optional_UniqueArray_i8::ctor_UniqueArray_i8_0(ret, &raw mut chars);
    }

    pub unsafe fn AddOSMethods(isolate: *mut Isolate, os_templ: Local<ObjectTemplate>) {
        if (*Shell_options.p()).enable_os_system.to_bool() {
            Template::Set_Isolate_ptr(
                Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
                isolate,
                c"system".as_ptr(),
                Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                    isolate,
                    Some(Self::System),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"setenv".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetEnvironment),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"unsetenv".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::UnsetEnvironment),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"umask".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetUMask),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"mkdirp".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::MakeDirectory),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"rmdir".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RemoveDirectory),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
    }

    pub unsafe fn FileExists(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            ThrowError_i8_array_ref::<28, 28>(isolate, c"exists() takes one argument".as_ptr() as *const [i8; 28]);
            return;
        }
        rt::local!(file_name, SafeUtf8Value);
        SafeUtf8Value::ctor(
            file_name,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
        );
        let _file_name = rt::guard(file_name);
        if !SafeUtf8Value::to_bool(file_name) {
            return;
        }
        rt::local!(stat_buf, stat);
        let exists = crate::lib::x86_64_linux_gnu::sys::stat::stat(SafeUtf8Value::op_deref(file_name), stat_buf) == 0;
        ReturnValue::<Value>::Set_T::<Boolean>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Boolean::New(isolate, exists),
        );
    }

    pub unsafe fn ChangeWorkingDirectory(path: *const string, print_error: bool) -> bool {
        let success = chdir(string::__Cr_c_str_const_e0295(path)) == 0;
        if !success && print_error {
            rt::fprintf(
                *stderr.p(),
                c"Failed to change directory to %s: %s\n".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(path), strerror(*__errno_location())),
            );
        }
        success
    }
}

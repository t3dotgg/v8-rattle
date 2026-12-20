// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-posix.cc

use crate::imports::{
    __errno_location, chdir, close, connect, dup2, execvp, exit, fcntl_2, fork, gettimeofday, kill, mkdir, pipe, recv,
    rmdir, select_i32, send, setenv, socket, stderr, strerror, umask, unsetenv, usleep, waitid, waitpid, write,
};
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, NewStringType, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::netinet::in_::sockaddr_in;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseI8UniqueArray, optional_2};
use crate::lib::string::{string, strrchr};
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
use crate::src::base::macros::bit_cast;
use crate::src::base::unique_array::UniqueArray;
use crate::src::d8::d8::{DisallowReassignment, SHELL_OPTIONS, SafeUtf8Value, Shell, throw_error, throw_error_string};

/// If the buffer ends in the middle of a UTF-8 sequence then we return
/// the length of the string up to but not including the incomplete UTF-8
/// sequence.  If the buffer ends with a valid UTF-8 sequence then we
/// return the whole buffer.
pub unsafe fn length_without_incomplete_utf8(buffer: *mut i8, len: i32) -> i32 {
    let mut answer = len;
    // 1-byte encoding.
    // 2-byte encoding.
    // 3-byte encoding.
    // 4-byte encoding.
    // Subsequent bytes of a multi-byte encoding.
    let mut multi_byte_bytes_seen: i32 = 0;
    while answer > 0 {
        let c = *buffer.offset((answer - 1) as isize) as i32;
        // Ends in valid single-byte sequence?
        if (c & UTF8_SINGLE_BYTE_MASK) == UTF8_SINGLE_BYTE_VALUE {
            return answer;
        }
        // Ends in one or more subsequent bytes of a multi-byte value?
        if (c & MULTI_BYTE_MASK) == MULTI_BYTE_VALUE {
            multi_byte_bytes_seen = multi_byte_bytes_seen.wrapping_add(1);
            answer -= 1;
        } else if (c & UTF8_TWO_BYTE_MASK) == UTF8_TWO_BYTE_VALUE {
            if multi_byte_bytes_seen >= 1 {
                return answer.wrapping_add(2);
            }
            return answer.wrapping_sub(1);
        } else if (c & UTF8_THREE_BYTE_MASK) == UTF8_THREE_BYTE_VALUE {
            if multi_byte_bytes_seen >= 2 {
                return answer.wrapping_add(3);
            }
            return answer.wrapping_sub(1);
        } else if (c & UTF8_FOUR_BYTE_MASK) == UTF8_FOUR_BYTE_VALUE {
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
pub const UTF8_SINGLE_BYTE_MASK: i32 = 0x80;

pub const UTF8_SINGLE_BYTE_VALUE: i32 = 0;

/// 2-byte encoding.
pub const UTF8_TWO_BYTE_MASK: i32 = 0xE0;

pub const UTF8_TWO_BYTE_VALUE: i32 = 0xC0;

/// 3-byte encoding.
pub const UTF8_THREE_BYTE_MASK: i32 = 0xF0;

pub const UTF8_THREE_BYTE_VALUE: i32 = 0xE0;

/// 4-byte encoding.
pub const UTF8_FOUR_BYTE_MASK: i32 = 0xF8;

pub const UTF8_FOUR_BYTE_VALUE: i32 = 0xF0;

/// Subsequent bytes of a multi-byte encoding.
pub const MULTI_BYTE_MASK: i32 = 0xC0;

pub const MULTI_BYTE_VALUE: i32 = 0x80;

/// Suspends the thread until there is data available from the child process.
/// Returns false on timeout, true on data ready.
pub unsafe fn wait_on_fd(fd: i32, mut read_timeout: i32, total_timeout: i32, start_time: *const timeval) -> bool {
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
    let words = &raw mut (*readfds).fds_bits[0] as *mut u64;
    let count = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words, 0u64, count);
    let d0: i32 = 0;
    let d1 = words.add(count) as usize as i32;
    let words_2 = &raw mut (*writefds).fds_bits[0] as *mut u64;
    let count_2 = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words_2, 0u64, count_2);
    let d0_2: i32 = 0;
    let d1_2 = words_2.add(count_2) as usize as i32;
    let words_3 = &raw mut (*exceptfds).fds_bits[0] as *mut u64;
    let count_3 = size_of::<fd_set>() / size_of::<isize>();
    rt::store_words(words_3, 0u64, count_3);
    let d0_3: i32 = 0;
    let d1_3 = words_3.add(count_3) as usize as i32;
    *(&raw mut (*readfds).fds_bits as *mut isize).offset((fd / (8 * size_of::<isize>() as i32)) as isize) |=
        1usize.wrapping_shl((fd % (8 * size_of::<isize>() as i32)) as u32) as isize;
    *(&raw mut (*exceptfds).fds_bits as *mut isize).offset((fd / (8 * size_of::<isize>() as i32)) as isize) |=
        1usize.wrapping_shl((fd % (8 * size_of::<isize>() as i32)) as u32) as isize;
    if read_timeout == -1 || (total_timeout != -1 && total_timeout.wrapping_sub(gone) < read_timeout) {
        read_timeout = total_timeout.wrapping_sub(gone);
    }
    timeout.tv_usec = (read_timeout % 1000 * 1000) as isize;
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
pub unsafe fn time_is_out(start_time: *const timeval, total_time: *const i32) -> bool {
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
/// bail out of the system() function early.  If you don't ever do a waitpid on
/// a subprocess then it turns into one of those annoying 'zombie processes'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZombieProtector {
    pub pid: i32,
}

impl ZombieProtector {
    #[inline]
    pub unsafe fn new(pid: i32) -> Self { Self { pid } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).pid != 0 {
            waitpid((*this).pid, std::ptr::null_mut::<i32>(), 0);
        }
    }
}

impl rt::Destroy for ZombieProtector {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZombieProtector) { ZombieProtector::destroy(this) }
}

/// A utility class that closes a file descriptor when it goes out of scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpenFDCloser {
    pub fd: i32,
}

impl OpenFDCloser {
    #[inline]
    pub unsafe fn new(fd: i32) -> Self { Self { fd } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { close((*this).fd); }
}

impl rt::Destroy for OpenFDCloser {
    #[inline(always)]
    unsafe fn destroy(this: *mut OpenFDCloser) { OpenFDCloser::destroy(this) }
}

/// A utility class that takes the array of command arguments and puts then in an
/// array of new[]ed UTF-8 C strings.  Deallocates them again when it goes out of
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecArgs {
    pub exec_args: [*mut i8; (ExecArgs::MAX_ARGS + 1) as usize],
}

impl ExecArgs {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).exec_args[0] = std::ptr::null_mut::<i8>(); }

    #[inline]
    pub unsafe fn init(this: *mut Self, isolate: *mut Isolate, arg0: Local<Value>, command_args: Local<Array>) -> bool {
        rt::object!(prog = SafeUtf8Value::construct(isolate, arg0));
        if !SafeUtf8Value::to_bool(prog) {
            return false;
        }
        let len = SafeUtf8Value::length(prog).wrapping_add(3);
        let c_arg = rt::operator_new_array(rt::array_size::<i8>(len, 0)) as *mut i8;
        rt::snprintf(c_arg, len, c"%s".as_ptr(), rt::va!(SafeUtf8Value::deref(prog)));
        (*this).exec_args[0] = c_arg;
        let mut i: i32 = 1;
        let mut j: u32 = 0;
        while j < Array::length(Local::<Array>::arrow(&raw const command_args)) {
            {
                let mut arg = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local(
                    &Object::get(
                        Local::<Array>::arrow(&raw const command_args) as *mut Object,
                        Isolate::get_current_context(isolate),
                        Local::<Value>::from_local_integer(Integer::make(isolate, j as i32)),
                    ),
                    &raw mut arg,
                ) {
                    *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
                    return false;
                }
                rt::object!(utf8_arg = SafeUtf8Value::construct(isolate, arg));
                if !SafeUtf8Value::to_bool(utf8_arg) {
                    *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>(); // Consistent state for destructor.
                    return false;
                }
                let len = SafeUtf8Value::length(utf8_arg).wrapping_add(1);
                let c_arg = rt::operator_new_array(rt::array_size::<i8>(len, 0)) as *mut i8;
                rt::snprintf(c_arg, len, c"%s".as_ptr(), rt::va!(SafeUtf8Value::deref(utf8_arg)));
                *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize) = c_arg;
            }
            i = i.wrapping_add(1);
            j += 1;
        }
        *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
        true
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        for i in 0..Self::MAX_ARGS {
            if (*(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize)).is_null() {
                return;
            }
            let p = *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize);
            if !p.is_null() {
                rt::operator_delete_array(p as *mut rt::c_void);
            }
            *(&raw mut (*this).exec_args as *mut *mut i8).offset(i as isize) = std::ptr::null_mut::<i8>();
        }
    }

    pub const MAX_ARGS: u32 = 1000;

    #[inline]
    pub unsafe fn arg_array(this: *const Self) -> *const *mut i8 { &raw const (*this).exec_args as *const *mut i8 }

    #[inline]
    pub unsafe fn arg0(this: *const Self) -> *const i8 { (*this).exec_args[0] }
}

impl rt::Destroy for ExecArgs {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecArgs) { ExecArgs::destroy(this) }
}

/// Gets the optional timeouts from the arguments to the system() call.
pub unsafe fn get_timeouts(
    info: *const FunctionCallbackInfo<Value>,
    read_timeout: *mut i32,
    total_timeout: *mut i32,
) -> bool {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    if FunctionCallbackInfo::<Value>::length(info) > 3 {
        if Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3))) {
            *total_timeout = Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)),
                Isolate::get_current_context(isolate),
            ));
        } else {
            throw_error::<36, 36>(isolate, rt::literal(b"system: Argument 4 must be a number\0"));
            return false;
        }
    }
    if FunctionCallbackInfo::<Value>::length(info) > 2 {
        if Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2))) {
            *read_timeout = Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)),
                Isolate::get_current_context(isolate),
            ));
        } else {
            throw_error::<36, 36>(isolate, rt::literal(b"system: Argument 3 must be a number\0"));
            return false;
        }
    }
    true
}

pub unsafe fn v8_strerror(isolate: *mut Isolate, err: i32) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        strerror(err),
        NewStringType::Normal,
        -1,
    ))
}

pub const READ_FD: i32 = 0;

pub const WRITE_FD: i32 = 1;

/// This is run in the child process after fork() but before exec().  It normally
/// ends with the child process being replaced with the desired child program.
/// It only returns if an error occurred.
pub unsafe fn exec_subprocess(exec_error_fds: *mut i32, stdout_fds: *mut i32, exec_args: *const ExecArgs) {
    close(*exec_error_fds.offset(READ_FD as isize)); // Don't need this in the child.
    close(*stdout_fds.offset(READ_FD as isize)); // Don't need this in the child.
    close(1); // Close stdout.
    dup2(*stdout_fds.offset(WRITE_FD as isize), 1); // Dup pipe fd to stdout.
    close(*stdout_fds.offset(WRITE_FD as isize)); // Don't need the original fd now.
    fcntl_2(*exec_error_fds.offset(WRITE_FD as isize), 2, 1);
    execvp(ExecArgs::arg0(exec_args), ExecArgs::arg_array(exec_args));
    // Only get here if the exec failed.  Write errno to the parent to tell
    // them it went wrong.  If it went well the pipe is closed.
    let mut err = *__errno_location();
    let mut bytes_written: isize = 0;
    loop {
        bytes_written =
            write(*exec_error_fds.offset(WRITE_FD as isize), &raw mut err as *const rt::c_void, size_of::<i32>());
        if !(bytes_written == -1 && *__errno_location() == 4) {
            break;
        }
    }
    // Return (and exit child process).
}

/// Runs in the parent process.  Checks that the child was able to exec (closing
/// the file desriptor), or reports an error if it failed.
pub unsafe fn child_launched_ok(isolate: *mut Isolate, exec_error_fds: *mut i32) -> bool {
    let mut bytes_read: isize = 0;
    let mut err: i32 = 0;
    loop {
        bytes_read = read(*exec_error_fds.offset(READ_FD as isize), &raw mut err as *mut rt::c_void, size_of::<i32>());
        if !(bytes_read == -1 && *__errno_location() == 4) {
            break;
        }
    }
    if bytes_read != 0 {
        throw_error_string(isolate, v8_strerror(isolate, err));
        return false;
    }
    true
}

/// Accumulates the output from the child in a string handle.  Returns true if it
/// succeeded or false if an exception was thrown.
pub unsafe fn get_stdout(
    isolate: *mut Isolate,
    child_fd: i32,
    start_time: *const timeval,
    read_timeout: i32,
    total_timeout: i32,
) -> Local<Value> {
    let mut accumulator = String::empty(isolate);
    let mut fullness: i32 = 0;
    rt::local!(buffer, [i8; STDOUT_READ_BUFFER_SIZE as usize]);
    if fcntl_2(child_fd, 4, 0o4000) != 0 {
        return throw_error_string(isolate, v8_strerror(isolate, *__errno_location()));
    }
    let mut bytes_read: i32 = 0;
    'outer: loop {
        'next: {
            bytes_read = read(
                child_fd,
                (buffer as *mut i8).offset(fullness as isize) as *mut rt::c_void,
                STDOUT_READ_BUFFER_SIZE.wrapping_sub(fullness) as usize,
            ) as i32;
            if bytes_read == -1 {
                if *__errno_location() == 11 {
                    if !wait_on_fd(child_fd, read_timeout, total_timeout, start_time)
                        || time_is_out(start_time, &raw const total_timeout)
                    {
                        return throw_error::<29, 29>(isolate, rt::literal(b"Timed out waiting for output\0"));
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
                    bytes_read + fullness
                } else {
                    length_without_incomplete_utf8(buffer as *mut i8, bytes_read.wrapping_add(fullness))
                };
                let addition = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    buffer as *const i8,
                    NewStringType::Normal,
                    length,
                ));
                accumulator = String::concat(isolate, accumulator, addition);
                if accumulator.base.base.is_empty() {
                    return throw_error::<22, 22>(isolate, rt::literal(b"String limit exceeded\0"));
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
    Local::from_local(accumulator)
}

pub const STDOUT_READ_BUFFER_SIZE: i32 = 4096;

/// Get exit status of child.
pub unsafe fn wait_for_child(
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
        if (read_timeout != -1 && useconds / 1000 > read_timeout) || time_is_out(start_time, &raw const total_timeout) {
            throw_error::<43, 43>(isolate, rt::literal(b"Timed out waiting for process to terminate\0"));
            kill(pid, 2);
            return false;
        }
    }
    if (*child_info).si_code == CLD_KILLED as i32 {
        rt::local!(message, [i8; 999]);
        rt::snprintf(
            message as *mut i8,
            rt::len(message),
            c"Child killed by signal %d".as_ptr(),
            rt::va!((*(*child_info)._sifields._sigchld()).si_status),
        );
        throw_error::<999, 999>(isolate, message);
        return false;
    }
    if (*child_info).si_code == CLD_EXITED as i32 && (*(*child_info)._sifields._sigchld()).si_status != 0 {
        rt::local!(message, [i8; 999]);
        rt::snprintf(
            message as *mut i8,
            rt::len(message),
            c"Child exited with status %d".as_ptr(),
            rt::va!((*(*child_info)._sifields._sigchld()).si_status),
        );
        throw_error::<999, 999>(isolate, message);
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
    pub unsafe fn system(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut read_timeout: i32 = -1;
        let mut total_timeout: i32 = -1;
        if !get_timeouts(info, &raw mut read_timeout, &raw mut total_timeout) {
            return;
        }
        let command_args: Local<Array> = if FunctionCallbackInfo::<Value>::length(info) > 1 {
            if !Value::is_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1))) {
                throw_error::<36, 36>(isolate, rt::literal(b"system: Argument 2 must be an array\0"));
                return;
            }
            FunctionCallbackInfo::<Value>::index(info, 1).as_array()
        } else {
            Array::make(isolate, 0)
        };
        if Array::length(Local::<Array>::arrow(&raw const command_args)) > ExecArgs::MAX_ARGS {
            throw_error::<31, 31>(isolate, rt::literal(b"Too many arguments to system()\0"));
            return;
        }
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            throw_error::<30, 30>(isolate, rt::literal(b"Too few arguments to system()\0"));
            return;
        }
        let mut start_time = rt::room!(timeval);
        gettimeofday(&raw mut start_time, std::ptr::null_mut::<rt::c_void>());
        rt::object!(exec_args = ExecArgs::construct());
        if !ExecArgs::init(exec_args, isolate, FunctionCallbackInfo::<Value>::index(info, 0), command_args) {
            return;
        }
        let mut exec_error_fds = rt::room!([i32; 2]);
        let mut stdout_fds = rt::room!([i32; 2]);
        if pipe(&raw mut exec_error_fds as *mut i32) != 0 {
            throw_error::<21, 21>(isolate, rt::literal(b"pipe syscall failed.\0"));
            return;
        }
        if pipe(&raw mut stdout_fds as *mut i32) != 0 {
            throw_error::<21, 21>(isolate, rt::literal(b"pipe syscall failed.\0"));
            return;
        }
        let pid = fork();
        if pid == 0 {
            // Child process.
            exec_subprocess(&raw mut exec_error_fds as *mut i32, &raw mut stdout_fds as *mut i32, exec_args);
            exit(1);
        }
        // Parent process.  Ensure that we clean up if we exit this function early.
        rt::scoped!(ZombieProtector, child_waiter = ZombieProtector::new(pid));
        close(exec_error_fds[WRITE_FD as usize]);
        close(stdout_fds[WRITE_FD as usize]);
        let _error_read_closer = rt::scoped(OpenFDCloser::new(exec_error_fds[READ_FD as usize]));
        let _stdout_read_closer = rt::scoped(OpenFDCloser::new(stdout_fds[READ_FD as usize]));
        if !child_launched_ok(isolate, &raw mut exec_error_fds as *mut i32) {
            return;
        }
        let accumulator =
            get_stdout(isolate, stdout_fds[READ_FD as usize], &raw const start_time, read_timeout, total_timeout);
        if Value::is_undefined(Local::<Value>::arrow(&raw const accumulator)) {
            kill(pid, 2); // On timeout, kill the subprocess.
            ReturnValue::<Value>::set_local::<Value>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                accumulator,
            );
            return;
        }
        if !wait_for_child(isolate, pid, &raw mut child_waiter, &raw const start_time, read_timeout, total_timeout) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            accumulator,
        );
    }

    /// os.umask(alue) calls the umask system call and returns the old umask.
    pub unsafe fn set_u_mask(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<27, 27>(isolate, rt::literal(b"umask() takes one argument\0"));
            return;
        }
        if Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            let previous = umask(Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            )) as u32) as i32;
            ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), previous);
        } else {
            throw_error::<33, 33>(isolate, rt::literal(b"umask() argument must be numeric\0"));
        }
    }
}

pub unsafe fn check_its_a_directory(isolate: *mut Isolate, directory: *mut i8) -> bool {
    rt::local!(stat_buf, stat);
    let stat_result = crate::lib::x86_64_linux_gnu::sys::stat::stat(directory, stat_buf);
    if stat_result != 0 {
        throw_error_string(isolate, v8_strerror(isolate, *__errno_location()));
        return false;
    }
    if ((*stat_buf).st_mode & 0o040000) != 0 {
        return true;
    }
    throw_error_string(isolate, v8_strerror(isolate, 17));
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
        check_its_a_directory(isolate, directory)
    } else if *__errno_location() == 2 {
        // Intermediate path element is missing.
        let last_slash = strrchr(directory, b'/' as i32);
        if last_slash.is_null() {
            throw_error_string(isolate, v8_strerror(isolate, *__errno_location()));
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
            return check_its_a_directory(isolate, directory);
        }
        throw_error_string(isolate, v8_strerror(isolate, *__errno_location()));
        false
    } else {
        throw_error_string(isolate, v8_strerror(isolate, *__errno_location()));
        false
    }
}

impl Shell {
    /// os.mkdirp(name, mask) creates a directory.  The mask (if present) is anded
    /// with the current umask.  Intermediate directories are created if necessary.
    /// An exception is not thrown if the directory already exists.  Analogous to
    /// the "mkdir -p" command.
    pub unsafe fn make_directory(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let mut mask: u32 = 0o777;
        if FunctionCallbackInfo::<Value>::length(info) == 2 {
            if Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1))) {
                mask = Maybe::<i32>::from_just_move(&mut Value::int32_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                    Isolate::get_current_context(isolate),
                )) as u32;
            } else {
                throw_error::<41, 41>(isolate, rt::literal(b"mkdirp() second argument must be numeric\0"));
                return;
            }
        } else if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<36, 36>(isolate, rt::literal(b"mkdirp() takes one or two arguments\0"));
            return;
        }
        rt::object!(directory = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(directory) {
            return;
        }
        mkdirp(isolate, SafeUtf8Value::deref(directory), mask);
    }

    pub unsafe fn remove_directory(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<28, 28>(isolate, rt::literal(b"rmdir() takes one arguments\0"));
            return;
        }
        rt::object!(directory = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(directory) {
            return;
        }
        rmdir(SafeUtf8Value::deref(directory));
    }

    /// os.setenv(variable, value) sets an environment variable.  Repeated calls to
    /// this method leak memory due to the API of setenv in the standard C library.
    pub unsafe fn set_environment(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            throw_error::<29, 29>(isolate, rt::literal(b"setenv() takes two arguments\0"));
            return;
        }
        rt::object!(var = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(var) {
            return;
        }
        rt::object!(value = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 1)));
        if !SafeUtf8Value::to_bool(value) {
            return;
        }
        setenv(SafeUtf8Value::deref(var), SafeUtf8Value::deref(value), 1);
    }

    pub unsafe fn unset_environment(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            throw_error::<30, 30>(isolate, rt::literal(b"unsetenv() takes one argument\0"));
            return;
        }
        rt::object!(var = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(var) {
            return;
        }
        unsetenv(SafeUtf8Value::deref(var));
    }

    pub unsafe fn read_chars_from_tcp_port(
        ret: *mut optional_2<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>,
        name: *const i8,
    ) {
        let sockfd = socket(2, SOCK_STREAM as i32, 0);
        if sockfd < 0 {
            rt::fprintf(*stderr.p(), c"Failed to create IPv4 socket\n".as_ptr(), rt::va!());
            *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
            return;
        }
        // Create an address for localhost:PORT where PORT is specified by the shell
        // option --read-from-tcp-port.
        rt::local!(serv_addr, sockaddr_in);
        rt::memset_inline(serv_addr as *mut rt::c_void, 0i32, size_of::<sockaddr_in>());
        (*serv_addr).sin_family = 2;
        (*serv_addr).sin_addr.s_addr = __bswap_32(0x7f000001);
        (*serv_addr).sin_port = __bswap_16(DisallowReassignment::<i32, false>::to_i32(
            &raw const (*SHELL_OPTIONS.p()).read_from_tcp_port,
        ) as u16);
        if connect(sockfd, serv_addr as *const sockaddr, size_of::<sockaddr_in>() as u32) < 0 {
            rt::fprintf(
                *stderr.p(),
                c"Failed to connect to localhost:%d\n".as_ptr(),
                rt::va!(DisallowReassignment::<i32, false>::get(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)),
            );
            close(sockfd);
            *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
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
                        DisallowReassignment::<i32, false>::get(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)
                    ),
                );
                close(sockfd);
                *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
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
                    DisallowReassignment::<i32, false>::get(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)
                ),
            );
            close(sockfd);
            *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
            return;
        }
        // Reinterpretet the received file length as a signed big-endian integer.
        let file_length = bit_cast::<u32, i32>(&__bswap_32(big_endian_file_length));
        if file_length < 0 {
            rt::fprintf(
                *stderr.p(),
                c"Received length %d for %s from localhost:%d\n".as_ptr(),
                rt::va!(
                    file_length,
                    name,
                    DisallowReassignment::<i32, false>::get(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)
                ),
            );
            close(sockfd);
            *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
            return;
        }
        // Allocate the output array.
        let mut chars = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut chars, file_length as usize);
        let _chars = rt::guard(&raw mut chars);
        // Now keep receiving and copying until the whole file is received.
        let mut total_received: isize = 0;
        while total_received < file_length as isize {
            received = recv(
                sockfd,
                <UniqueArray<i8>>::data(&raw const chars).offset(total_received) as *mut rt::c_void,
                (file_length as isize).wrapping_sub(total_received) as usize,
                0,
            );
            if received < 0 {
                rt::fprintf(
                    *stderr.p(),
                    c"Failed to receive %s from localhost:%d\n".as_ptr(),
                    rt::va!(
                        name,
                        DisallowReassignment::<i32, false>::get(&raw const (*SHELL_OPTIONS.p()).read_from_tcp_port)
                    ),
                );
                close(sockfd);
                *ret = optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::from_nullopt_t(NULLOPT);
                return;
            }
            total_received = total_received.wrapping_add(received);
        }
        close(sockfd);
        optional_2::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::construct_from_v_i8(ret, &raw mut chars);
    }

    pub unsafe fn add_os_methods(isolate: *mut Isolate, os_templ: Local<ObjectTemplate>) {
        if SHELL_OPTIONS.enable_os_system.to_bool() {
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
                isolate,
                c"system".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    isolate,
                    Some(Self::system),
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"setenv".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_environment),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"unsetenv".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::unset_environment),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"umask".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_u_mask),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"mkdirp".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::make_directory),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const os_templ) as *mut Template,
            isolate,
            c"rmdir".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::remove_directory),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
    }

    pub unsafe fn file_exists(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            throw_error::<28, 28>(isolate, rt::literal(b"exists() takes one argument\0"));
            return;
        }
        rt::object!(file_name = SafeUtf8Value::construct(isolate, FunctionCallbackInfo::<Value>::index(info, 0)));
        if !SafeUtf8Value::to_bool(file_name) {
            return;
        }
        rt::local!(stat_buf, stat);
        let exists = crate::lib::x86_64_linux_gnu::sys::stat::stat(SafeUtf8Value::deref(file_name), stat_buf) == 0;
        ReturnValue::<Value>::set_local::<Boolean>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Boolean::make(isolate, exists),
        );
    }

    pub unsafe fn change_working_directory(path: *const string, print_error: bool) -> bool {
        let success = chdir(string::c_str(path)) == 0;
        if !success && print_error {
            rt::fprintf(
                *stderr.p(),
                c"Failed to change directory to %s: %s\n".as_ptr(),
                rt::va!(string::c_str(path), strerror(*__errno_location())),
            );
        }
        success
    }
}

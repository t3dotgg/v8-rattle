// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-file.cc, src/logging/log-file.h

use crate::builtin::__va_list_tag;
use crate::imports::{fflush, stdout};
use crate::lib::ctype::isprint;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::Shl;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_posix::LOG_FILE_OPEN_MODE;
use crate::src::base::strings::vsnprintf;
use crate::src::base::strong_alias::{SafeHeapObjectSize, print_safe_heap_object_size};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string_heap_object;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String, StringShape};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::src::utils::allocation::new_array;
use crate::src::utils::ostreams::{AsHex, OFStream, print_as_hex};
use crate::src::utils::version::Version;
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogSeparator {
    Separator,
}

/// Functions and data for performing output of log messages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFile {
    pub logger: Ptr<V8FileLogger>,
    pub file_name: string,
    /// When logging is active output_handle is used to store a pointer to log
    /// destination.  mutex should be acquired before using output_handle.
    pub output_handle: Ptr<IOFILE>,
    pub os: OFStream,
    /// mutex is a Mutex used for enforcing exclusive
    /// access to the formatting buffer and the log file or log memory buffer.
    pub mutex: Mutex,
    /// Buffer used for formatting log messages. This is a singleton buffer and
    /// mutex should be acquired before using it.
    pub format_buffer: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
}

impl LogFile {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.format_buffer.destroy();
        self.mutex.destroy();
        self.os.destroy();
        self.file_name.destroy();
    }
}

/// Utility class for formatting log messages. It escapes the given messages
/// and then appends them to the static buffer in Log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFileMessageBuilder {
    pub log: Ptr<LogFile>,
    pub lock_guard: NoGarbageCollectionMutexGuard,
}

impl LogFileMessageBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.lock_guard.destroy(); }

    /// Delegate insertion to the underlying {log}.
    /// All appended strings are escaped to maintain one-line log entries.
    #[inline]
    pub unsafe fn shl<T: Copy>(&self, value: T) -> Ptr<Self>
    where
        ostream: Shl<T>,
    {
        <ostream as Shl<T>>::shl(&self.log.os.p().cast::<ostream>(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(&self, value: T) -> Ptr<Self>
    where
        Ptr<ostream>: OpShl<T>,
    {
        <Ptr<ostream> as OpShl<T>>::op_shl(self.log.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_i8(&self, value: Ptr<i8>) -> Ptr<Self> {
        print_str(self.log.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_safe_heap_object_size(&self, value: SafeHeapObjectSize) -> Ptr<Self> {
        print_safe_heap_object_size(self.log.os.p().cast(), value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_as_hex(&self, value: AsHex) -> Ptr<Self> {
        print_as_hex(self.log.os.p().cast(), value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_i32(&self, value: FlagValue<i32>) -> Ptr<Self> {
        self.log.os.p().cast::<ostream>().shl_i32(value.to_value());
        self.p()
    }
}

impl rt::Destroy for LogFileMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogFileMessageBuilder) { LogFileMessageBuilder::destroy(&*this) }
}

impl LogFile {
    /// Size of buffer used for formatting log messages.
    pub const MESSAGE_BUFFER_SIZE: i32 = 2048;

    #[inline]
    pub unsafe fn mutex(&self) -> Ptr<Mutex> { self.mutex.p() }
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, event: T) -> Ptr<ostream>;
}

pub static LOG_TO_TEMPORARY_FILE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"+".as_ptr()));

pub static LOG_TO_CONSOLE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"-".as_ptr()));

impl LogFile {
    pub unsafe fn create_output_handle(file_name: Ptr<string>) -> Ptr<IOFILE> {
        // If we're logging anything, we need to open the log file.
        if !V8_FLAGS.log.to_value() {
            Ptr::null()
        } else if Self::is_logging_to_console(Ptr::to(&mut rt::scoped(string::new_copy(file_name)).0)) {
            *stdout.p()
        } else if Self::is_logging_to_temporary_file(Ptr::to(&mut rt::scoped(string::new_copy(file_name)).0)) {
            OS::open_temporary_file()
        } else {
            OS::f_open(file_name.c_str(), *LOG_FILE_OPEN_MODE.p())
        }
    }

    pub unsafe fn is_logging_to_console(file_name: Ptr<string>) -> bool {
        file_name.compare_value(*LOG_TO_CONSOLE.p()) == 0
    }

    pub unsafe fn is_logging_to_temporary_file(file_name: Ptr<string>) -> bool {
        file_name.compare_value(*LOG_TO_TEMPORARY_FILE.p()) == 0
    }

    pub unsafe fn construct(&self, logger: Ptr<V8FileLogger>, file_name: Ptr<string>) {
        self.m().logger = logger;
        self.m().file_name = string::new_copy(file_name);
        self.m().output_handle =
            { Self::create_output_handle(Ptr::to(&mut rt::scoped(string::new_copy(file_name)).0)) };
        self.os.construct(if self.output_handle.is_null() { *stdout.p() } else { self.output_handle });
        self.mutex.construct();
        self.m().format_buffer = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(new_array::<i8>(
            Self::MESSAGE_BUFFER_SIZE as usize,
        ));
        if !self.output_handle.is_null() {
            self.write_log_header();
        }
    }

    pub unsafe fn write_log_header(&self) {
        rt::object!(msg = LogFileMessageBuilder::construct(self.p()));
        let next = LogSeparator::Separator;
        msg.shl_str(c"v8-version".p())
            .shl_log_separator(next)
            .shl(Version::get_major())
            .shl_log_separator(next)
            .shl(Version::get_minor())
            .shl_log_separator(next)
            .shl(Version::get_build())
            .shl_log_separator(next)
            .shl(Version::get_patch());
        if rt::strlen(Version::get_embedder()) != 0 {
            msg.shl_log_separator(next).shl_str(Version::get_embedder());
        }
        msg.shl_log_separator(next).shl(Version::is_candidate());
        msg.write_to_log_file();
        msg.shl_str(c"v8-platform".p())
            .shl_log_separator(next)
            .shl_str(c"linux".p())
            .shl_log_separator(next)
            .shl_str(c"linux".p());
        msg.write_to_log_file();
    }

    /// Use this method to create an instance of LogFile::MessageBuilder. This
    /// method will return null if logging is disabled.
    pub unsafe fn new_message_builder(
        &self,
    ) -> unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>> {
        // Fast check of is_logging() without taking the lock. Bail out immediately if
        // logging isn't enabled.
        if !self.logger.is_logging() {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<LogFileMessageBuilder>()).cast::<LogFileMessageBuilder>();
        p.construct(self.p());
        rt::scoped!(unique_ptr<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>, result = unique_ptr::<LogFileMessageBuilder, default_delete<LogFileMessageBuilder>>::with_ptr(p));
        // The first invocation of is_logging() might still read an old value. It is
        // fine if a background thread starts logging a bit later, but we want to
        // avoid background threads continue logging after logging was already closed.
        if !self.logger.is_logging() {
            return unique_ptr::new();
        }
        // DCHECK_NOT_NULL(format_buffer.get());
        unique_ptr::new_move(result.p())
    }

    /// Frees all resources acquired in Initialize and Open... functions.
    /// When a temporary file is used for the log, returns its stream descriptor,
    /// leaving the file open.
    pub unsafe fn close(&self) -> Ptr<IOFILE> {
        let mut result: Ptr<IOFILE> = Ptr::null();
        if !self.output_handle.is_null() {
            fflush(self.output_handle.raw());
            result = self.output_handle;
        }
        self.m().output_handle = Ptr::null();
        self.format_buffer.reset();
        result
    }

    pub unsafe fn file_name(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.file_name.p()); }
}

impl LogFileMessageBuilder {
    /// Create a message builder starting from position 0.
    /// This acquires the mutex in the log as well.
    pub unsafe fn construct(&self, log: Ptr<LogFile>) {
        self.m().log = log;
        self.m().lock_guard = NoGarbageCollectionMutexGuard::new(self.log.mutex.p());
    }

    pub unsafe fn append_string_string(&self, str_: Tagged<String>, length_limit: optional_2<i32>) {
        if str_.base.is_null() {
            return;
        }
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct_from_string(str_));
        let mut length = str_.length() as i32;
        if length_limit.to_bool() {
            length = length.min(*length_limit.deref_mut());
        }
        for i in 0..length {
            let c = str_.get_with_access_guard(i as u32, access_guard);
            if c <= 0xFF {
                self.append_character(c as i8);
            } else {
                // Escape non-ascii characters.
                self.append_raw_format_string(c"\\u%04x".p(), rt::va!((c & 0xFFFF) as i32));
            }
        }
    }

    pub unsafe fn append_string(&self, str_: Vector<i8>) {
        let mut i = str_.begin();
        while i < str_.end() {
            self.append_character(*i);
            i = i.add(1);
        }
    }

    pub unsafe fn append_string_str(&self, str_: Ptr<i8>) {
        if str_.is_null() {
            return;
        }
        self.append_string_str_with_length(str_, rt::strlen(str_), true);
    }

    pub unsafe fn append_string_str_with_length(&self, str_: Ptr<i8>, length: usize, is_one_byte: bool) {
        if str_.is_null() {
            return;
        }
        if is_one_byte {
            for i in 0..length {
                self.append_character(*str_.add(i));
            }
        } else {
            rt::dcheck!(length % 2 == 0);
            let mut i: usize = 0;
            while i.wrapping_add(1) < length {
                self.append_two_byte_character(*str_.add(i), *str_.add(i.wrapping_add(1)));
                i = i.wrapping_add(2);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn append_format_string(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let length = self.format_string_into_buffer(format, args.p().cast());
        for i in 0..length {
            self.append_character(*self.log.format_buffer.index(i as usize));
        }
    }

    pub unsafe fn append_two_byte_character(&self, c1: i8, c2: i8) {
        if c2 == 0 {
            self.append_character(c1);
        } else {
            // Escape non-printable characters.
            self.append_raw_format_string(c"\\u%02x%02x".p(), rt::va!(c1 as i32 & 0xFF, c2 as i32 & 0xFF));
        }
    }

    pub unsafe fn append_character(&self, c: i8) {
        if isprint(c as i32) != 0 {
            if c as u8 == b',' {
                // Escape commas to avoid adding column separators.
                self.append_raw_string(c"\\x2C".p());
            } else if c == 92 {
                self.append_raw_string(c"\\\\".p());
            } else {
                // Safe, printable ascii character.
                self.append_raw_character(c);
            }
        } else if c as u8 == b'\n' {
            // Escape newlines to avoid adding row separators.
            self.append_raw_string(c"\\n".p());
        } else {
            // Escape non-printable characters.
            self.append_raw_format_string(c"\\x%02x".p(), rt::va!(c as i32 & 0xFF));
        }
    }

    pub unsafe fn append_symbol_name(&self, symbol: Tagged<Symbol>) {
        rt::dcheck!(!symbol.base.is_null());
        let os = self.log.os.p();
        print_str(os.cast(), c"symbol(".p());
        if !is_undefined(symbol.description().base) {
            print_str(os.cast(), c"\"".p());
            self.append_symbol_name_details(
                cast::<String, Union<String, Undefined>, _, _>(symbol.description()),
                false,
            );
            print_str(os.cast(), c"\" ".p());
        }
        print_str(
            print_str(os.cast(), c"hash ".p()).shl_2(Some(hex_plain)).shl_u32(symbol.hash()).shl_2(Some(dec_plain)),
            c")".p(),
        );
    }

    pub unsafe fn append_symbol_name_details(&self, str_: Tagged<String>, show_impl_info: bool) {
        if str_.base.is_null() {
            return;
        }
        let os = self.log.os.p();
        let mut limit = str_.length() as i32;
        if limit > 0x1000 {
            limit = 0x1000;
        }
        if show_impl_info {
            print_i8(os.cast(), if str_.is_one_byte_representation() { b'a' as i8 } else { b'2' as i8 });
            if StringShape::new(str_).is_external() {
                print_i8(os.cast(), b'e' as i8);
            }
            if StringShape::new(str_).is_internalized() {
                print_i8(os.cast(), b'#' as i8);
            }
            print_i8(print_i8(os.cast(), b':' as i8).shl_u32(str_.length()), b':' as i8);
        }
        self.append_string_string(str_, optional_2::from_value_2(limit));
    }

    /// Prints the format string into |log->format_buffer|. Returns the length
    /// of the result, or MESSAGE_BUFFER_SIZE if it was truncated.
    pub unsafe fn format_string_into_buffer(&self, format: Ptr<i8>, args: Ptr<__va_list_tag>) -> i32 {
        let buf = Vector::with_data(self.log.format_buffer.get(), LogFile::MESSAGE_BUFFER_SIZE as usize);
        let mut length = vsnprintf(span::from_value(buf), format, args);
        // |length| is -1 if output was truncated.
        if length == -1 {
            length = LogFile::MESSAGE_BUFFER_SIZE;
        }
        rt::dcheck!(length <= LogFile::MESSAGE_BUFFER_SIZE);
        rt::dcheck!(length >= 0);
        length
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn append_raw_format_string(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let length = self.format_string_into_buffer(format, args.p().cast());
        for i in 0..length {
            // DCHECK_NE(log->format_buffer[i], '\0');
            self.append_raw_character(*self.log.format_buffer.index(i as usize));
        }
    }

    pub unsafe fn append_raw_string(&self, str_: Ptr<i8>) { print_str(self.log.os.p().cast(), str_); }

    pub unsafe fn append_raw_character(&self, c: i8) { print_i8(self.log.os.p().cast(), c); }

    /// Finish the current log line an flush the it to the log file.
    pub unsafe fn write_to_log_file(&self) { self.log.os.p().cast::<ostream>().shl(Some(endl_plain)); }

    pub unsafe fn shl_str(&self, string: Ptr<i8>) -> Ptr<Self> {
        self.append_string_str(string);
        self.p()
    }

    pub unsafe fn shl_void(&self, pointer: Ptr<rt::c_void>) -> Ptr<Self> {
        let os = self.log.os.p();
        // Manually format the pointer since on Windows we do not consistently
        // get a "0x" prefix.
        print_str(os.cast(), c"0x".p())
            .shl_2(Some(hex_plain))
            .shl_isize(pointer.raw() as usize as isize)
            .shl_2(Some(dec_plain));
        self.p()
    }

    pub unsafe fn shl_i8_2(&self, c: i8) -> Ptr<Self> {
        self.append_character(c);
        self.p()
    }

    pub unsafe fn shl_string(&self, string: Tagged<String>) -> Ptr<Self> {
        self.append_string_string(string, optional_2::from_nullopt_t(NULLOPT));
        self.p()
    }

    pub unsafe fn shl_symbol(&self, symbol: Tagged<Symbol>) -> Ptr<Self> {
        self.append_symbol_name(symbol);
        self.p()
    }

    pub unsafe fn shl_name(&self, name: Tagged<Name>) -> Ptr<Self> {
        if is_string_heap_object(name.base) {
            self.append_string_string(cast::<String, Name, _, _>(name), optional_2::from_nullopt_t(NULLOPT));
        } else {
            self.append_symbol_name(cast::<Symbol, Name, _, _>(name));
        }
        self.p()
    }

    pub unsafe fn shl_log_separator(&self, separator: LogSeparator) -> Ptr<Self> {
        // Skip escaping to create a new column.
        self.append_raw_character(b',' as i8);
        self.p()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/logging/log_file.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

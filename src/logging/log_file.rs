// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-file.cc, src/logging/log-file.h

use crate::builtin::__va_list_tag;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{fflush, stdout};
use crate::lib::ctype::isprint;
use crate::lib::ios::{dec, hex};
use crate::lib::memory::{UniquePtrI8Array, UniquePtrMessageBuilder};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{Shl, basic_ostream, print_i8, print_str};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_posix::LOG_FILE_OPEN_MODE;
use crate::src::base::strings::vsn_print_f;
use crate::src::base::strong_alias::{StrongAlias, print_gc_epoch};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::logging::log::{PrintLogEventListenerEvent, V8FileLogger};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string_heap_object;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String, StringShape};
use crate::src::objects::tagged::{Tagged, TaggedStringUnion};
use crate::src::objects::union::Union;
use crate::src::utils::allocation::new_array;
use crate::src::utils::ostreams::{AsHex, OFStream, print_as_hex};
use crate::src::utils::version::Version;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogSeparator {
    Separator,
}

/// Functions and data for performing output of log messages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFile {
    pub logger: *mut V8FileLogger,
    pub file_name: basic_string<i8>,
    /// When logging is active output_handle is used to store a pointer to log
    /// destination.  mutex should be acquired before using output_handle.
    pub output_handle: *mut IOFILE,
    pub os: OFStream,
    /// mutex is a Mutex used for enforcing exclusive
    /// access to the formatting buffer and the log file or log memory buffer.
    pub mutex: Mutex,
    /// Buffer used for formatting log messages. This is a singleton buffer and
    /// mutex should be acquired before using it.
    pub format_buffer: UniquePtrI8Array,
}

impl LogFile {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrI8Array::destroy(&raw mut (*this).format_buffer);
        Mutex::destroy(&raw mut (*this).mutex);
        OFStream::destroy(&raw mut (*this).os);
        <basic_string<i8>>::destroy(&raw mut (*this).file_name);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for LogFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LogFile::destroy(this) }
}

/// Utility class for formatting log messages. It escapes the given messages
/// and then appends them to the static buffer in Log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFileMessageBuilder {
    pub log: *mut LogFile,
    pub lock_guard: NoGarbageCollectionMutexGuard,
}

impl LogFileMessageBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NoGarbageCollectionMutexGuard::destroy(&raw mut (*this).lock_guard); }

    /// Delegate insertion to the underlying {log}.
    /// All appended strings are escaped to maintain one-line log entries.
    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        basic_ostream: Shl<T>,
    {
        <basic_ostream as Shl<T>>::shl(&raw mut (*(*this).log).os as *mut basic_ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        *mut basic_ostream: PrintLogEventListenerEvent<T>,
    {
        <*mut basic_ostream as PrintLogEventListenerEvent<T>>::print_log_event_listener_event(
            &raw mut (*(*this).log).os as *mut basic_ostream,
            value,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_i8(this: *mut Self, value: *mut i8) -> *mut Self {
        print_str(&raw mut (*(*this).log).os as *mut basic_ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_safe_heap_object_size(this: *mut Self, value: StrongAlias<HeapObjectSizeTag, u32>) -> *mut Self {
        print_gc_epoch::<HeapObjectSizeTag>(&raw mut (*(*this).log).os as *mut basic_ostream, &raw const value);
        this
    }

    #[inline]
    pub unsafe fn shl_as_hex(this: *mut Self, value: AsHex) -> *mut Self {
        print_as_hex(&raw mut (*(*this).log).os as *mut basic_ostream, &raw const value);
        this
    }

    #[inline]
    pub unsafe fn shl_i32(this: *mut Self, value: FlagValue<i32>) -> *mut Self {
        basic_ostream::shl_i32(&raw mut (*(*this).log).os as *mut basic_ostream, value.to_i32());
        this
    }
}

impl rt::Destroy for LogFileMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogFileMessageBuilder) { LogFileMessageBuilder::destroy(this) }
}

impl LogFile {
    /// Size of buffer used for formatting log messages.
    pub const MESSAGE_BUFFER_SIZE: i32 = 2048;

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex }
}

impl Destroy<(), (), (), 0, 0, 0> for LogFileMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LogFileMessageBuilder::destroy(this) }
}

pub static LOG_TO_TEMPORARY_FILE: rt::Const<*const i8> = rt::Const::new(c"+".as_ptr());

pub static LOG_TO_CONSOLE: rt::Const<*const i8> = rt::Const::new(c"-".as_ptr());

impl LogFile {
    pub unsafe fn create_output_handle(file_name: *mut basic_string<i8>) -> *mut IOFILE {
        // If we're logging anything, we need to open the log file.
        if !(*V8_FLAGS.p()).log.to_bool() {
            std::ptr::null_mut::<IOFILE>()
        } else if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), file_name);
            Self::is_logging_to_console(t.live())
        } {
            *stdout.p()
        } else if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), file_name);
            Self::is_logging_to_temporary_file(t.live())
        } {
            OS::open_temporary_file()
        } else {
            OS::f_open(<basic_string<i8>>::c_str(file_name), *LOG_FILE_OPEN_MODE.p())
        }
    }

    pub unsafe fn is_logging_to_console(file_name: *mut basic_string<i8>) -> bool {
        <basic_string<i8>>::compare_s(file_name, *LOG_TO_CONSOLE.p()) == 0
    }

    pub unsafe fn is_logging_to_temporary_file(file_name: *mut basic_string<i8>) -> bool {
        <basic_string<i8>>::compare_s(file_name, *LOG_TO_TEMPORARY_FILE.p()) == 0
    }
}

pub trait Construct<T, U>: Sized {
    unsafe fn construct(this: *mut Self, enabled_features: T, compile_imports: *mut U);
}

impl LogFile {
    pub unsafe fn construct(this: *mut Self, logger: *mut V8FileLogger, file_name: *mut basic_string<i8>) {
        (*this).logger = logger;
        <basic_string<i8>>::construct_copy(&raw mut (*this).file_name, file_name);
        (*this).output_handle = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), file_name);
            Self::create_output_handle(t.live())
        };
        OFStream::construct(
            &raw mut (*this).os,
            if (*this).output_handle.is_null() { *stdout.p() } else { (*this).output_handle },
        );
        Mutex::construct(&raw mut (*this).mutex);
        (*this).format_buffer = UniquePtrI8Array::with_ptr(new_array::<i8>(Self::MESSAGE_BUFFER_SIZE as usize));
        if !(*this).output_handle.is_null() {
            Self::write_log_header(this);
        }
    }
}

impl Construct<*mut V8FileLogger, basic_string<i8>> for LogFile {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, logger: *mut V8FileLogger, file_name: *mut basic_string<i8>) {
        LogFile::construct(this, logger, file_name)
    }
}

impl LogFile {
    pub unsafe fn write_log_header(this: *mut Self) {
        rt::object!(msg = LogFileMessageBuilder::construct(this));
        let next = LogSeparator::Separator;
        LogFileMessageBuilder::shl::<i32>(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl::<i32>(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl::<i32>(
                            LogFileMessageBuilder::shl_log_separator(
                                LogFileMessageBuilder::shl::<i32>(
                                    LogFileMessageBuilder::shl_log_separator(
                                        LogFileMessageBuilder::shl_str(msg, c"v8-version".as_ptr()),
                                        next,
                                    ),
                                    Version::get_major(),
                                ),
                                next,
                            ),
                            Version::get_minor(),
                        ),
                        next,
                    ),
                    Version::get_build(),
                ),
                next,
            ),
            Version::get_patch(),
        );
        if rt::strlen(Version::get_embedder()) != 0 {
            LogFileMessageBuilder::shl_str(
                LogFileMessageBuilder::shl_log_separator(msg, next),
                Version::get_embedder(),
            );
        }
        LogFileMessageBuilder::shl::<bool>(
            LogFileMessageBuilder::shl_log_separator(msg, next),
            Version::is_candidate(),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
        LogFileMessageBuilder::shl_str(
            LogFileMessageBuilder::shl_log_separator(
                LogFileMessageBuilder::shl_str(
                    LogFileMessageBuilder::shl_log_separator(
                        LogFileMessageBuilder::shl_str(msg, c"v8-platform".as_ptr()),
                        next,
                    ),
                    c"linux".as_ptr(),
                ),
                next,
            ),
            c"linux".as_ptr(),
        );
        LogFileMessageBuilder::write_to_log_file(msg);
    }

    /// Use this method to create an instance of LogFile::MessageBuilder. This
    /// method will return null if logging is disabled.
    pub unsafe fn new_message_builder(this: *mut Self) -> UniquePtrMessageBuilder {
        // Fast check of is_logging() without taking the lock. Bail out immediately if
        // logging isn't enabled.
        if !V8FileLogger::is_logging((*this).logger) {
            return UniquePtrMessageBuilder::new();
        }
        let p = rt::operator_new(size_of::<LogFileMessageBuilder>()) as *mut LogFileMessageBuilder;
        LogFileMessageBuilder::construct(p, this);
        rt::scoped!(UniquePtrMessageBuilder, result = UniquePtrMessageBuilder::with_p(p));
        // The first invocation of is_logging() might still read an old value. It is
        // fine if a background thread starts logging a bit later, but we want to
        // avoid background threads continue logging after logging was already closed.
        if !V8FileLogger::is_logging((*this).logger) {
            return UniquePtrMessageBuilder::new();
        }
        UniquePtrMessageBuilder::new_move(&raw mut result)
    }

    /// Frees all resources acquired in Initialize and Open... functions.
    /// When a temporary file is used for the log, returns its stream descriptor,
    /// leaving the file open.
    pub unsafe fn close(this: *mut Self) -> *mut IOFILE {
        let mut result: *mut IOFILE = std::ptr::null_mut::<IOFILE>();
        if !(*this).output_handle.is_null() {
            fflush((*this).output_handle);
            result = (*this).output_handle;
        }
        (*this).output_handle = std::ptr::null_mut::<IOFILE>();
        UniquePtrI8Array::reset(&raw mut (*this).format_buffer);
        result
    }

    pub unsafe fn file_name(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).file_name);
    }
}

impl LogFileMessageBuilder {
    /// Create a message builder starting from position 0.
    /// This acquires the mutex in the log as well.
    pub unsafe fn construct(this: *mut Self, log: *mut LogFile) {
        (*this).log = log;
        (*this).lock_guard = NoGarbageCollectionMutexGuard::new(&raw mut (*(*this).log).mutex);
    }

    pub unsafe fn append_string_string(this: *mut Self, str_: Tagged<String>, mut length_limit: optional<i32>) {
        if str_.base.is_null() {
            return;
        }
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct_from_string(str_));
        let mut length = String::length(str_.arrow()) as i32;
        if length_limit.to_bool() {
            length = length.min(*optional::<i32>::deref_mut(&raw mut length_limit));
        }
        for i in 0..length {
            let c = String::get_with_access_guard(str_.arrow(), i as u32, access_guard);
            if c <= 0xFF {
                Self::append_character(this, c as i8);
            } else {
                // Escape non-ascii characters.
                Self::append_raw_format_string(this, c"\\u%04x".as_ptr(), rt::va!((c & 0xFFFF) as i32));
            }
        }
    }

    pub unsafe fn append_string(this: *mut Self, str_: ConstVector<i8>) {
        let mut i = str_.begin();
        while i < str_.end() {
            Self::append_character(this, *i);
            i = i.add(1);
        }
    }

    pub unsafe fn append_string_str(this: *mut Self, str_: *const i8) {
        if str_.is_null() {
            return;
        }
        Self::append_string_str_with_length(this, str_, rt::strlen(str_), true);
    }

    pub unsafe fn append_string_str_with_length(this: *mut Self, str_: *const i8, length: usize, is_one_byte: bool) {
        if str_.is_null() {
            return;
        }
        if is_one_byte {
            for i in 0..length {
                Self::append_character(this, *str_.add(i));
            }
        } else {
            let mut i: usize = 0;
            while i.wrapping_add(1) < length {
                Self::append_two_byte_character(this, *str_.add(i), *str_.add(i.wrapping_add(1)));
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn append_format_string(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let length = Self::format_string_into_buffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::append_character(this, *(*(*this).log).format_buffer.index(i as usize));
        }
    }

    pub unsafe fn append_two_byte_character(this: *mut Self, c1: i8, c2: i8) {
        if c2 == 0 {
            Self::append_character(this, c1);
        } else {
            // Escape non-printable characters.
            Self::append_raw_format_string(this, c"\\u%02x%02x".as_ptr(), rt::va!(c1 as i32 & 0xFF, c2 as i32 & 0xFF));
        }
    }

    pub unsafe fn append_character(this: *mut Self, c: i8) {
        if isprint(c as i32) != 0 {
            if c as u8 == b',' {
                // Escape commas to avoid adding column separators.
                Self::append_raw_string(this, c"\\x2C".as_ptr());
            } else if c == 92 {
                Self::append_raw_string(this, c"\\\\".as_ptr());
            } else {
                // Safe, printable ascii character.
                Self::append_raw_character(this, c);
            }
        } else if c as u8 == b'\n' {
            // Escape newlines to avoid adding row separators.
            Self::append_raw_string(this, c"\\n".as_ptr());
        } else {
            // Escape non-printable characters.
            Self::append_raw_format_string(this, c"\\x%02x".as_ptr(), rt::va!(c as i32 & 0xFF));
        }
    }

    pub unsafe fn append_symbol_name(this: *mut Self, symbol: Tagged<Symbol>) {
        let os = &raw mut (*(*this).log).os;
        print_str(os as *mut basic_ostream, c"symbol(".as_ptr());
        if !is_undefined(Symbol::description(symbol.arrow()).base) {
            print_str(os as *mut basic_ostream, c"\"".as_ptr());
            Self::append_symbol_name_details(
                this,
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Symbol::description(
                    symbol.arrow(),
                )),
                false,
            );
            print_str(os as *mut basic_ostream, c"\" ".as_ptr());
        }
        print_str(
            basic_ostream::shl_2(
                basic_ostream::shl_u32(
                    basic_ostream::shl_2(print_str(os as *mut basic_ostream, c"hash ".as_ptr()), Some(hex)),
                    Name::hash(symbol.arrow() as *const Name),
                ),
                Some(dec),
            ),
            c")".as_ptr(),
        );
    }

    pub unsafe fn append_symbol_name_details(this: *mut Self, str_: Tagged<String>, show_impl_info: bool) {
        if str_.base.is_null() {
            return;
        }
        let os = &raw mut (*(*this).log).os;
        let mut limit = String::length(str_.arrow()) as i32;
        if limit > 0x1000 {
            limit = 0x1000;
        }
        if show_impl_info {
            print_i8(
                os as *mut basic_ostream,
                if String::is_one_byte_representation(str_.arrow()) { b'a' as i8 } else { b'2' as i8 },
            );
            if StringShape::new(str_).is_external() {
                print_i8(os as *mut basic_ostream, b'e' as i8);
            }
            if StringShape::new(str_).is_internalized() {
                print_i8(os as *mut basic_ostream, b'#' as i8);
            }
            print_i8(
                basic_ostream::shl_u32(print_i8(os as *mut basic_ostream, b':' as i8), String::length(str_.arrow())),
                b':' as i8,
            );
        }
        Self::append_string_string(this, str_, optional::<i32>::from_v_ref(limit));
    }

    /// Prints the format string into |log->format_buffer|. Returns the length
    /// of the result, or MESSAGE_BUFFER_SIZE if it was truncated.
    pub unsafe fn format_string_into_buffer(this: *mut Self, format: *const i8, args: *mut __va_list_tag) -> i32 {
        let buf = Vector::<i8>::with_data((*(*this).log).format_buffer.get(), LogFile::MESSAGE_BUFFER_SIZE as usize);
        let mut length = vsn_print_f(<span<i8>>::from_r(buf), format, args);
        // |length| is -1 if output was truncated.
        if length == -1 {
            length = LogFile::MESSAGE_BUFFER_SIZE;
        }
        length
    }

    pub unsafe fn append_raw_format_string(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let length = Self::format_string_into_buffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::append_raw_character(this, *(*(*this).log).format_buffer.index(i as usize));
        }
    }

    pub unsafe fn append_raw_string(this: *mut Self, str_: *const i8) {
        print_str(&raw mut (*(*this).log).os as *mut basic_ostream, str_);
    }

    pub unsafe fn append_raw_character(this: *mut Self, c: i8) {
        print_i8(&raw mut (*(*this).log).os as *mut basic_ostream, c);
    }

    /// Finish the current log line an flush the it to the log file.
    pub unsafe fn write_to_log_file(this: *mut Self) {
        basic_ostream::shl(&raw mut (*(*this).log).os as *mut basic_ostream, Some(endl));
    }

    pub unsafe fn shl_str(this: *mut Self, string: *const i8) -> *mut Self {
        Self::append_string_str(this, string);
        this
    }

    pub unsafe fn shl_void(this: *mut Self, pointer: *mut rt::c_void) -> *mut Self {
        let os = &raw mut (*(*this).log).os;
        // Manually format the pointer since on Windows we do not consistently
        // get a "0x" prefix.
        basic_ostream::shl_2(
            basic_ostream::shl_isize(
                basic_ostream::shl_2(print_str(os as *mut basic_ostream, c"0x".as_ptr()), Some(hex)),
                pointer as usize as isize,
            ),
            Some(dec),
        );
        this
    }

    pub unsafe fn shl_i8_2(this: *mut Self, c: i8) -> *mut Self {
        Self::append_character(this, c);
        this
    }

    pub unsafe fn shl_string(this: *mut Self, string: Tagged<String>) -> *mut Self {
        Self::append_string_string(this, string, optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT));
        this
    }

    pub unsafe fn shl_symbol(this: *mut Self, symbol: Tagged<Symbol>) -> *mut Self {
        Self::append_symbol_name(this, symbol);
        this
    }

    pub unsafe fn shl_name(this: *mut Self, name: Tagged<Name>) -> *mut Self {
        if is_string_heap_object(name.base) {
            Self::append_string_string(
                this,
                cast::<Tagged<Name>, Tagged<String>, String, Name>(name),
                optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
            );
        } else {
            Self::append_symbol_name(this, cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name));
        }
        this
    }

    pub unsafe fn shl_log_separator(this: *mut Self, separator: LogSeparator) -> *mut Self {
        // Skip escaping to create a new column.
        Self::append_raw_character(this, b',' as i8);
        this
    }
}

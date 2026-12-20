// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-file.cc, src/logging/log-file.h

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{fflush, stdout};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{unique_ptr_MessageBuilder, unique_ptr_i8_array};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::ctype::isprint;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_posix::OS_LogFileOpenMode;
use crate::src::base::strings::VSNPrintF;
use crate::src::base::strong_alias::{StrongAlias, op_shl};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::logging::code_events::{LogEventListener_CodeTag, LogEventListener_Event};
use crate::src::logging::log::{V8FileLogger, op_shl_CodeTag};
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::heap_object::IsString_Tagged_HeapObject;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, StringShape, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::utils::allocation::NewArray;
use crate::src::utils::ostreams::{AsHex, OFStream};
use crate::src::utils::version::Version;

pub static LogFile_kLogToTemporaryFile: rt::Const<*const i8> = rt::Const::new(c"+".as_ptr());

pub static LogFile_kLogToConsole: rt::Const<*const i8> = rt::Const::new(c"-".as_ptr());

impl LogFile {
    pub unsafe fn CreateOutputHandle(file_name: *mut string) -> *mut _IO_FILE {
        // If we're logging anything, we need to open the log file.
        if !(*v8_flags.p()).log.to_bool() {
            std::ptr::null_mut::<_IO_FILE>()
        } else if {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_366d5(t_1.p(), file_name);
            Self::IsLoggingToConsole(t_1.live())
        } {
            *stdout.p()
        } else if {
            rt::temp!(t_2, string);
            string::__Cr_ctor_string_ref_366d5(t_2.p(), file_name);
            Self::IsLoggingToTemporaryFile(t_2.live())
        } {
            OS::OpenTemporaryFile()
        } else {
            OS::FOpen(string::__Cr_c_str_const_e0295(file_name), *OS_LogFileOpenMode.p())
        }
    }

    pub unsafe fn IsLoggingToConsole(file_name: *mut string) -> bool {
        string::compare(file_name, *LogFile_kLogToConsole.p()) == 0
    }

    pub unsafe fn IsLoggingToTemporaryFile(file_name: *mut string) -> bool {
        string::compare(file_name, *LogFile_kLogToTemporaryFile.p()) == 0
    }

    pub unsafe fn ctor(this: *mut Self, logger: *mut V8FileLogger, file_name: *mut string) {
        (*this).logger_ = logger;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).file_name_, file_name);
        (*this).output_handle_ = {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_366d5(t_1.p(), file_name);
            Self::CreateOutputHandle(t_1.live())
        };
        OFStream::ctor(
            &raw mut (*this).os_,
            if (*this).output_handle_.is_null() { *stdout.p() } else { (*this).output_handle_ },
        );
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).format_buffer_ = unique_ptr_i8_array::new_445(NewArray::<i8>(Self::kMessageBufferSize as usize));
        if !(*this).output_handle_.is_null() {
            Self::WriteLogHeader(this);
        }
    }

    pub unsafe fn WriteLogHeader(this: *mut Self) {
        rt::local!(msg, LogFile_MessageBuilder);
        LogFile_MessageBuilder::ctor(msg, this);
        let _msg = rt::guard(msg);
        let kNext = log_separator::kSeparator;
        LogFile_MessageBuilder::op_shl_i32(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_i32(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_i32(
                            LogFile_MessageBuilder::op_shl_LogSeparator(
                                LogFile_MessageBuilder::op_shl_i32(
                                    LogFile_MessageBuilder::op_shl_LogSeparator(
                                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"v8-version".as_ptr()),
                                        kNext,
                                    ),
                                    Version::GetMajor(),
                                ),
                                kNext,
                            ),
                            Version::GetMinor(),
                        ),
                        kNext,
                    ),
                    Version::GetBuild(),
                ),
                kNext,
            ),
            Version::GetPatch(),
        );
        if rt::strlen(Version::GetEmbedder()) != 0 {
            LogFile_MessageBuilder::op_shl_const_i8_ptr(
                LogFile_MessageBuilder::op_shl_LogSeparator(msg, kNext),
                Version::GetEmbedder(),
            );
        }
        LogFile_MessageBuilder::op_shl_bool(
            LogFile_MessageBuilder::op_shl_LogSeparator(msg, kNext),
            Version::IsCandidate(),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
        LogFile_MessageBuilder::op_shl_const_i8_ptr(
            LogFile_MessageBuilder::op_shl_LogSeparator(
                LogFile_MessageBuilder::op_shl_const_i8_ptr(
                    LogFile_MessageBuilder::op_shl_LogSeparator(
                        LogFile_MessageBuilder::op_shl_const_i8_ptr(msg, c"v8-platform".as_ptr()),
                        kNext,
                    ),
                    c"linux".as_ptr(),
                ),
                kNext,
            ),
            c"linux".as_ptr(),
        );
        LogFile_MessageBuilder::WriteToLogFile(msg);
    }

    /// Use this method to create an instance of LogFile::MessageBuilder. This
    /// method will return null if logging is disabled.
    pub unsafe fn NewMessageBuilder(this: *mut Self) -> unique_ptr_MessageBuilder {
        // Fast check of is_logging() without taking the lock. Bail out immediately if
        // logging isn't enabled.
        if !V8FileLogger::is_logging((*this).logger_) {
            return unique_ptr_MessageBuilder::new_157();
        }
        let p_1 = rt::operator_new(size_of::<LogFile_MessageBuilder>()) as *mut LogFile_MessageBuilder;
        LogFile_MessageBuilder::ctor(p_1, this);
        let mut result = unique_ptr_MessageBuilder::new_165(p_1);
        let _result = rt::guard(&raw mut result);
        // The first invocation of is_logging() might still read an old value. It is
        // fine if a background thread starts logging a bit later, but we want to
        // avoid background threads continue logging after logging was already closed.
        if !V8FileLogger::is_logging((*this).logger_) {
            return unique_ptr_MessageBuilder::new_157();
        }
        unique_ptr_MessageBuilder::new(&raw mut result)
    }

    /// Frees all resources acquired in Initialize and Open... functions.
    /// When a temporary file is used for the log, returns its stream descriptor,
    /// leaving the file open.
    pub unsafe fn Close(this: *mut Self) -> *mut _IO_FILE {
        let mut result: *mut _IO_FILE = std::ptr::null_mut::<_IO_FILE>();
        if !(*this).output_handle_.is_null() {
            fflush((*this).output_handle_);
            result = (*this).output_handle_;
        }
        (*this).output_handle_ = std::ptr::null_mut::<_IO_FILE>();
        unique_ptr_i8_array::__Cr_reset_mutrtcvoid_e8569(
            &raw mut (*this).format_buffer_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        result
    }

    pub unsafe fn file_name(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).file_name_);
    }
}

impl LogFile_MessageBuilder {
    /// Create a message builder starting from position 0.
    /// This acquires the mutex in the log as well.
    pub unsafe fn ctor(this: *mut Self, log: *mut LogFile) {
        (*this).log_ = log;
        (*this).lock_guard_ = NoGarbageCollectionMutexGuard::new(&raw mut (*(*this).log_).mutex_);
    }

    pub unsafe fn AppendString_Tagged_String_(
        this: *mut Self,
        str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mut length_limit: __Cr_optional_15d95<i32>,
    ) {
        if str_.base.is_null() {
            return;
        }
        rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor(access_guard, str_);
        let _access_guard = rt::guard(access_guard);
        let mut length = String_::length(str_.op_arrow()) as i32;
        if length_limit.__Cr_to_bool_const_b2e93() {
            length = length.min(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut length_limit));
        }
        for i in 0..length {
            let c = String_::Get_SharedStringAccessGuardIfNeeded_ref(str_.op_arrow(), i as u32, access_guard);
            if c <= 0xFF {
                Self::AppendCharacter(this, c as i8);
            } else {
                // Escape non-ascii characters.
                Self::AppendRawFormatString(this, c"\\u%04x".as_ptr(), rt::va!((c & 0xFFFF) as i32));
            }
        }
    }

    pub unsafe fn AppendString_Vector_const_i8(this: *mut Self, str_: base_Vector_d161b<i8>) {
        let mut i = str_.begin();
        while i < str_.end() {
            Self::AppendCharacter(this, *i);
            i = i.add(1);
        }
    }

    pub unsafe fn AppendString(this: *mut Self, str_: *const i8) {
        if str_.is_null() {
            return;
        }
        Self::AppendString_usize(this, str_, rt::strlen(str_), true);
    }

    pub unsafe fn AppendString_usize(this: *mut Self, str_: *const i8, length: usize, is_one_byte: bool) {
        if str_.is_null() {
            return;
        }
        if is_one_byte {
            for i in 0..length {
                Self::AppendCharacter(this, *str_.add(i));
            }
        } else {
            let mut i: usize = 0;
            while i.wrapping_add(1) < length {
                Self::AppendTwoByteCharacter(this, *str_.add(i), *str_.add(i.wrapping_add(1)));
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn AppendFormatString(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let length = Self::FormatStringIntoBuffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::AppendCharacter(this, *(*(*this).log_).format_buffer_.__Cr_op_index_usize_const_49957(i as usize));
        }
    }

    pub unsafe fn AppendTwoByteCharacter(this: *mut Self, c1: i8, c2: i8) {
        if c2 == 0 {
            Self::AppendCharacter(this, c1);
        } else {
            // Escape non-printable characters.
            Self::AppendRawFormatString(this, c"\\u%02x%02x".as_ptr(), rt::va!(c1 as i32 & 0xFF, c2 as i32 & 0xFF));
        }
    }

    pub unsafe fn AppendCharacter(this: *mut Self, c: i8) {
        if isprint(c as i32) != 0 {
            if c as u8 == b',' {
                // Escape commas to avoid adding column separators.
                Self::AppendRawString(this, c"\\x2C".as_ptr());
            } else if c == 92 {
                Self::AppendRawString(this, c"\\\\".as_ptr());
            } else {
                // Safe, printable ascii character.
                Self::AppendRawCharacter(this, c);
            }
        } else if c as u8 == b'\n' {
            // Escape newlines to avoid adding row separators.
            Self::AppendRawString(this, c"\\n".as_ptr());
        } else {
            // Escape non-printable characters.
            Self::AppendRawFormatString(this, c"\\x%02x".as_ptr(), rt::va!(c as i32 & 0xFF));
        }
    }

    pub unsafe fn AppendSymbolName(this: *mut Self, symbol: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>) {
        let os = &raw mut (*(*this).log_).os_;
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"symbol(".as_ptr());
        if !IsUndefined_Tagged_HeapObject(Symbol::description(symbol.op_arrow()).base) {
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"\"".as_ptr());
            Self::AppendSymbolNameDetails(
                this,
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Symbol::description(symbol.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                false,
            );
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"\" ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_u32(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"hash ".as_ptr()),
                        Some(hex),
                    ),
                    Name::hash(symbol.op_arrow() as *const Name),
                ),
                Some(dec),
            ),
            c")".as_ptr(),
        );
    }

    pub unsafe fn AppendSymbolNameDetails(
        this: *mut Self,
        str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        show_impl_info: bool,
    ) {
        if str_.base.is_null() {
            return;
        }
        let os = &raw mut (*(*this).log_).os_;
        let mut limit = String_::length(str_.op_arrow()) as i32;
        if limit > 0x1000 {
            limit = 0x1000;
        }
        if show_impl_info {
            op_shl_char_traits_i8(
                os as *mut ostream,
                if String_::IsOneByteRepresentation(str_.op_arrow()) { b'a' as i8 } else { b'2' as i8 },
            );
            if StringShape::new_Tagged_String_(str_).IsExternal() {
                op_shl_char_traits_i8(os as *mut ostream, b'e' as i8);
            }
            if StringShape::new_Tagged_String_(str_).IsInternalized() {
                op_shl_char_traits_i8(os as *mut ostream, b'#' as i8);
            }
            op_shl_char_traits_i8(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8(os as *mut ostream, b':' as i8),
                    String_::length(str_.op_arrow()),
                ),
                b':' as i8,
            );
        }
        Self::AppendString_Tagged_String_(this, str_, __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(limit));
    }

    /// Prints the format string into |log_->format_buffer_|. Returns the length
    /// of the result, or kMessageBufferSize if it was truncated.
    pub unsafe fn FormatStringIntoBuffer(this: *mut Self, format: *const i8, args: *mut __va_list_tag) -> i32 {
        let buf = base_Vector_02473::<i8>::new_T_usize(
            (*(*this).log_).format_buffer_.get(),
            LogFile::kMessageBufferSize as usize,
        );
        let mut length = VSNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buf), format, args);
        // |length| is -1 if output was truncated.
        if length == -1 {
            length = LogFile::kMessageBufferSize;
        }
        length
    }

    pub unsafe fn AppendRawFormatString(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let length = Self::FormatStringIntoBuffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::AppendRawCharacter(this, *(*(*this).log_).format_buffer_.__Cr_op_index_usize_const_49957(i as usize));
        }
    }

    pub unsafe fn AppendRawString(this: *mut Self, str_: *const i8) {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*(*this).log_).os_ as *mut ostream, str_);
    }

    pub unsafe fn AppendRawCharacter(this: *mut Self, c: i8) {
        op_shl_char_traits_i8(&raw mut (*(*this).log_).os_ as *mut ostream, c);
    }

    /// Finish the current log line an flush the it to the log file.
    pub unsafe fn WriteToLogFile(this: *mut Self) {
        ostream::__Cr_op_shl_fn_54236(&raw mut (*(*this).log_).os_ as *mut ostream, Some(endl_i8_char_traits_i8));
    }

    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, string: *const i8) -> *mut Self {
        Self::AppendString(this, string);
        this
    }

    pub unsafe fn op_shl_void_ptr(this: *mut Self, pointer: *mut rt::c_void) -> *mut Self {
        let os = &raw mut (*(*this).log_).os_;
        // Manually format the pointer since on Windows we do not consistently
        // get a "0x" prefix.
        ostream::__Cr_op_shl_fn_912af(
            ostream::op_shl_isize(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"0x".as_ptr()),
                    Some(hex),
                ),
                pointer as usize as isize,
            ),
            Some(dec),
        );
        this
    }

    pub unsafe fn op_shl_i8(this: *mut Self, c: i8) -> *mut Self {
        Self::AppendCharacter(this, c);
        this
    }

    pub unsafe fn op_shl_Tagged_String_(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> *mut Self {
        Self::AppendString_Tagged_String_(this, string, __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt));
        this
    }

    pub unsafe fn op_shl_Tagged_Symbol(
        this: *mut Self,
        symbol: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
    ) -> *mut Self {
        Self::AppendSymbolName(this, symbol);
        this
    }

    pub unsafe fn op_shl_Tagged_Name(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> *mut Self {
        if IsString_Tagged_HeapObject(name.base) {
            Self::AppendString_Tagged_String_(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
                __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            );
        } else {
            Self::AppendSymbolName(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(name, SourceLocation::CurrentIfDebug()),
            );
        }
        this
    }

    pub unsafe fn op_shl_LogSeparator(this: *mut Self, separator: LogSeparator) -> *mut Self {
        // Skip escaping to create a new column.
        Self::AppendRawCharacter(this, b',' as i8);
        this
    }
}

pub type LogSeparator = i32;
pub mod log_separator {
    pub const kSeparator: i32 = 0;
}

/// Functions and data for performing output of log messages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFile {
    pub logger_: *mut V8FileLogger,
    pub file_name_: string,
    /// When logging is active output_handle_ is used to store a pointer to log
    /// destination.  mutex_ should be acquired before using output_handle_.
    pub output_handle_: *mut _IO_FILE,
    pub os_: OFStream,
    /// mutex_ is a Mutex used for enforcing exclusive
    /// access to the formatting buffer and the log file or log memory buffer.
    pub mutex_: Mutex,
    /// Buffer used for formatting log messages. This is a singleton buffer and
    /// mutex_ should be acquired before using it.
    pub format_buffer_: unique_ptr_i8_array,
}

impl LogFile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).format_buffer_);
        Mutex::dtor(&raw mut (*this).mutex_);
        OFStream::dtor(&raw mut (*this).os_);
        string::__Cr_dtor_8796b(&raw mut (*this).file_name_);
    }

    /// Size of buffer used for formatting log messages.
    pub const kMessageBufferSize: i32 = 2048;
}

/// Utility class for formatting log messages. It escapes the given messages
/// and then appends them to the static buffer in Log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFile_MessageBuilder {
    pub log_: *mut LogFile,
    pub lock_guard_: NoGarbageCollectionMutexGuard,
}

impl rt::Destroy for LogFile_MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogFile_MessageBuilder) { LogFile_MessageBuilder::dtor(this) }
}

impl LogFile_MessageBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NoGarbageCollectionMutexGuard::dtor(&raw mut (*this).lock_guard_); }

    /// Delegate insertion to the underlying {log_}.
    /// All appended strings are escaped to maintain one-line log entries.
    #[inline]
    pub unsafe fn op_shl_bool(this: *mut Self, value: bool) -> *mut Self {
        ostream::op_shl_bool(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_i8_ptr(this: *mut Self, value: *mut i8) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_void_ptr(this: *mut Self, value: *const rt::c_void) -> *mut Self {
        ostream::op_shl_void_ptr(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_f64(this: *mut Self, value: f64) -> *mut Self {
        ostream::op_shl_f64(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_i32(this: *mut Self, value: i32) -> *mut Self {
        ostream::op_shl_i32(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_isize(this: *mut Self, value: isize) -> *mut Self {
        ostream::op_shl_isize(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_fn(this: *mut Self, value: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> *mut Self {
        ostream::__Cr_op_shl_fn_912af(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u32(this: *mut Self, value: u32) -> *mut Self {
        ostream::op_shl_u32(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, value: usize) -> *mut Self {
        ostream::op_shl_usize(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_SafeHeapObjectSize(this: *mut Self, value: StrongAlias<HeapObjectSizeTag, u32>) -> *mut Self {
        op_shl::<HeapObjectSizeTag>(&raw mut (*(*this).log_).os_ as *mut ostream, &raw const value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_AsHex(this: *mut Self, value: AsHex) -> *mut Self {
        crate::src::utils::ostreams::op_shl(&raw mut (*(*this).log_).os_ as *mut ostream, &raw const value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_FlagValue_i32(this: *mut Self, value: FlagValue<i32>) -> *mut Self {
        ostream::op_shl_i32(&raw mut (*(*this).log_).os_ as *mut ostream, value.to_i32());
        this
    }

    #[inline]
    pub unsafe fn op_shl_CodeTag(this: *mut Self, value: LogEventListener_CodeTag) -> *mut Self {
        op_shl_CodeTag(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Event(this: *mut Self, value: LogEventListener_Event) -> *mut Self {
        crate::src::logging::log::op_shl(&raw mut (*(*this).log_).os_ as *mut ostream, value);
        this
    }
}

impl LogFile {
    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex_ }
}

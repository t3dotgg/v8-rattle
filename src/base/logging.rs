// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.cc, src/base/logging.h, src/base/logging.rs

use crate::builtin::__va_list_tag;
use crate::imports::{fflush, stderr, stdout};
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream, ostream_vtable,
};
use crate::lib::ctype::isprint;
use crate::lib::ios::{dec, hex, ios, ios_vtable};
use crate::lib::sstream::{ostringstream, ostringstream_vtable, stringbuf};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::abort_mode::{
    ControlledCrashesAreHarmless, DcheckFailuresAreIgnored, FatalErrorsWithNoSecurityImpactShouldExit,
};
use crate::src::base::bounded_page_allocator::PageFreeingMode;
use crate::src::base::platform::platform::OS;

pub static g_print_stack_trace: rt::Global<Option<unsafe fn()>> = rt::Global::new(None);

pub static g_dcheck_function: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> =
    rt::Global::new(Some(DefaultDcheckHandler));

pub static g_fatal_function: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> = rt::Global::new(None);

pub unsafe fn PrettyPrintChar(ret: *mut string, ch: i32) {
    rt::large!(oss, ostringstream);
    ostringstream::ctor(oss);
    let _oss = rt::guard(oss);
    match ch {
        0 => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\0'".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\''".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\\\'".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\a'".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\b'".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\f'".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\n'".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\r'".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\t'".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"'\\v'".as_ptr());
        }
        _ => {
            if isprint(ch) != 0 {
                op_shl_char_traits_i8(ostream::op_shl_i32(op_shl_char_traits_i8(oss as *mut ostream, 39), ch), 39);
            } else {
                ostream::__Cr_op_shl_fn_912af(ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(oss as *mut ostream, Some(hex)), c"\\x".as_ptr()), ch as u32), Some(dec));
            }
        }
    }
    ostringstream::str__const(ret, oss);
}

pub unsafe fn DefaultDcheckHandler(file: *const i8, line: i32, message: *const i8) {
    V8_Fatal(c"Debug check failed: %s.".as_ptr(), rt::va!(message))
}

pub unsafe fn SetPrintStackTrace(print_stack_trace: Option<unsafe fn()>) {
    *g_print_stack_trace.p() = print_stack_trace;
}

pub unsafe fn PrintStackTraceIfAvailable() {
    if (*g_print_stack_trace.p()).is_some() {
        rt::known(*g_print_stack_trace.p())();
    }
}

pub unsafe fn SetDcheckFunction(dcheck_function: Option<unsafe fn(*const i8, i32, *const i8)>) {
    *g_dcheck_function.p() = if dcheck_function.is_some() { dcheck_function } else { Some(DefaultDcheckHandler) };
}

pub unsafe fn SetFatalFunction(fatal_function: Option<unsafe fn(*const i8, i32, *const i8)>) {
    *g_fatal_function.p() = fatal_function;
}

pub unsafe fn FatalOOM(type_: OOMType, msg: *const i8) -> ! {
    let type_str: *const i8 = if type_ == oom_type::kProcess { c"process".as_ptr() } else { c"JavaScript".as_ptr() };
    OS::PrintError(c"\n\n#\n# Fatal %s out of memory: %s\n#".as_ptr(), rt::va!(type_str, msg));
    PrintStackTraceIfAvailable();
    fflush(*stderr.p());
    if FatalErrorsWithNoSecurityImpactShouldExit() { OS::ExitProcess(-1) } else { OS::Abort() }
}

pub unsafe fn FatalNoSecurityImpact(format: *const i8, va_: rt::Varargs) -> ! {
    OS::PrintError(c"\n\n#\n# Fatal error with no security impact:\n# ".as_ptr(), rt::va!());
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VPrintError(format, &raw mut arguments as *mut __va_list_tag);
    OS::PrintError(c"\n#\n".as_ptr(), rt::va!());
    PrintStackTraceIfAvailable();
    fflush(*stderr.p());
    if FatalErrorsWithNoSecurityImpactShouldExit() { OS::ExitProcess(-1) } else { OS::Abort() }
}

pub unsafe fn PrintCheckOperand_i8_ptr(ret: *mut string, cstr: *mut i8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8(ret: *mut string, ch: i8) { PrettyPrintChar(ret, ch as i32); }

pub unsafe fn PrintCheckOperand_const_i8_ptr(ret: *mut string, cstr: *const i8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_const_i8_ptr_141(ret: *mut string, cstr: *const i8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8_ptr_141(ret: *mut string, cstr: *mut i8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8_141(ret: *mut string, ch: i8) { PrettyPrintChar(ret, ch as i32); }

pub unsafe fn PrintCheckOperand_const_u8_ptr(ret: *mut string, cstr: *const u8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_u8_ptr(ret: *mut string, cstr: *mut u8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_u8(ret: *mut string, ch: u8) { PrettyPrintChar(ret, ch as i32); }

// FailureMessage is a stack allocated object which has a special marker field
// at the start and at the end. This makes it possible to retrieve the embedded
// message from the stack.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureMessage {
    pub start_marker_: usize,
    pub message_: [i8; 512],
    pub end_marker_: usize,
}

impl FailureMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, format: *const i8, arguments: *mut __va_list_tag) {
        (*this).start_marker_ = Self::kStartMarker;
        (*this).end_marker_ = Self::kEndMarker;
        rt::memset_inline(&raw mut (*this).message_ as *mut rt::c_void, 0i32, size_of::<[i8; 512]>());
        OS::VSNPrintF(&raw mut (*this).message_[0], size_of::<[i8; 512]>(), format, arguments);
    }

    pub const kStartMarker: usize = 0xdecade10;

    pub const kEndMarker: usize = 0xdecade11;
}

#[inline(never)]
pub unsafe fn V8_Fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    // Format the error message into a stack object for later retrieveal by the
    // crash processor.
    rt::large!(message, FailureMessage);
    FailureMessage::ctor(message, format, &raw mut arguments as *mut __va_list_tag);
    if !(*g_fatal_function.p()).is_none() {
        rt::known(*g_fatal_function.p())(file, line, &raw mut (*message).message_ as *const i8);
    }
    fflush(*stdout.p());
    fflush(*stderr.p());
    // Print the formatted message to stdout without cropping the output.
    if ControlledCrashesAreHarmless() {
        OS::PrintError(c"\n\n#\n# Safely terminating process\n# ".as_ptr(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::PrintError(c"The following harmless error was encountered: ".as_ptr(), rt::va!());
    } else {
        OS::PrintError(c"\n\n#\n# Fatal error\n# ".as_ptr(), rt::va!());
    }
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::VPrintError(format, &raw mut arguments as *mut __va_list_tag);
    // Print the message object's address to force stack allocation.
    OS::PrintError(c"\n#\n#\n#\n#FailureMessage Object: %p".as_ptr(), rt::va!(message));
    PrintStackTraceIfAvailable();
    fflush(*stderr.p());
    OS::Abort()
}

#[inline(never)]
pub unsafe fn V8_Dcheck(message: *const i8) {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    if DcheckFailuresAreIgnored() {
        OS::PrintError(c"# Ignoring debug check failure: %s\n".as_ptr(), rt::va!(message));
        return;
    }
    rt::known(*g_dcheck_function.p())(file, line, message);
}

// These string constants are pattern-matched by fuzzers.
pub static kUnimplementedCodeMessage: rt::Const<*const i8> = rt::Const::new(c"unimplemented code".as_ptr());

pub static kUnreachableCodeMessage: rt::Const<*const i8> = rt::Const::new(c"unreachable code".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut CheckMessageStream),
    pub delete: unsafe extern "C" fn(*mut CheckMessageStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageStream {
    pub vptr: *const rt::Table,
    pub __sb_: stringbuf,
    pub base: ios,
}

impl rt::Destroy for CheckMessageStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckMessageStream) { CheckMessageStream::dtor(this) }
}

unsafe extern "C" fn CheckMessageStream_VTT_0(p0: *mut ostringstream) { ostringstream::dtor(p0) }
unsafe extern "C" fn CheckMessageStream_VTT_1(p0: *mut ostringstream) {
    ostringstream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn CheckMessageStream_VTT_2(p0: *mut ios) {
    ostringstream::dtor((p0 as *mut u8).sub(112) as *mut ostringstream)
}
unsafe extern "C" fn CheckMessageStream_VTT_3(p0: *mut ios) {
    ostringstream::dtor((p0 as *mut u8).sub(112) as *mut ostringstream);
    rt::operator_delete((p0 as *mut u8).sub(112) as *mut rt::c_void);
}
unsafe extern "C" fn CheckMessageStream_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn CheckMessageStream_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn CheckMessageStream_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(112) as *mut ostream) }
unsafe extern "C" fn CheckMessageStream_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(112) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(112) as *mut rt::c_void);
}
static CheckMessageStream_VTT_TABLES: rt::Const<(
    rt::VTableOf<ostringstream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [112],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostringstream_vtable { destroy: CheckMessageStream_VTT_0, delete: CheckMessageStream_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-112],
        offset_to_top: -112,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: CheckMessageStream_VTT_2, delete: CheckMessageStream_VTT_3 },
    },
    rt::VTableOf {
        offsets: [112],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: CheckMessageStream_VTT_4, delete: CheckMessageStream_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-112],
        offset_to_top: -112,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: CheckMessageStream_VTT_6, delete: CheckMessageStream_VTT_7 },
    },
));
pub static CheckMessageStream_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const CheckMessageStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const CheckMessageStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const CheckMessageStream_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const CheckMessageStream_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const CheckMessageStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const CheckMessageStream_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn CheckMessageStream_VTABLE_0(p0: *mut CheckMessageStream) { CheckMessageStream::dtor(p0) }
unsafe extern "C" fn CheckMessageStream_VTABLE_1(p0: *mut CheckMessageStream) {
    CheckMessageStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn CheckMessageStream_VTABLE_2(p0: *mut ios) {
    CheckMessageStream::dtor((p0 as *mut u8).sub(112) as *mut CheckMessageStream)
}
unsafe extern "C" fn CheckMessageStream_VTABLE_3(p0: *mut ios) {
    CheckMessageStream::dtor((p0 as *mut u8).sub(112) as *mut CheckMessageStream);
    rt::operator_delete((p0 as *mut u8).sub(112) as *mut rt::c_void);
}
pub static CheckMessageStream_VTABLE: rt::Const<(
    rt::VTableOf<CheckMessageStream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [112],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckMessageStream_vtable { destroy: CheckMessageStream_VTABLE_0, delete: CheckMessageStream_VTABLE_1 },
    },
    rt::VTableOf {
        offsets: [-112],
        offset_to_top: -112,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: CheckMessageStream_VTABLE_2, delete: CheckMessageStream_VTABLE_3 },
    },
));

impl CheckMessageStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(112) as *mut ios);
        Self::ctor_base(this, CheckMessageStream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostringstream::ctor_base(this as *mut ostringstream, vtt.add(1));
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, CheckMessageStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(112) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostringstream::dtor_base(this as *mut ostringstream, vtt.add(1));
    }
}

pub type OOMType = i32;
pub mod oom_type {
    pub const kJavaScript: i32 = 0;
    pub const kProcess: i32 = 1;
}

pub unsafe fn PrintToString_const_void_ptr(ret: *mut string, ts: *mut *const rt::c_void) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_void_ptr(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_i32(ret: *mut string, ts: *mut i32) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_i32(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_i64(ret: *mut string, ts: *mut i64) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_i64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_isize(ret: *mut string, ts: *mut isize) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_isize(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_u32(ret: *mut string, ts: *mut u32) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_u32(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_u64(ret: *mut string, ts: *mut u64) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_u64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_usize(ret: *mut string, ts: *mut usize) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_usize(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_void_ptr(ret: *mut string, ts: *mut *mut rt::c_void) {
    rt::large!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_void_ptr(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
// except types explicitly specialized below.
pub unsafe fn PrintCheckOperand_const_void_ptr(ret: *mut string, mut val: *const rt::c_void) {
    PrintToString_const_void_ptr(ret, &raw mut val);
}

pub unsafe fn PrintCheckOperand_i32(ret: *mut string, mut val: i32) { PrintToString_i32(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_i64(ret: *mut string, mut val: i64) { PrintToString_i64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_isize(ret: *mut string, mut val: isize) { PrintToString_isize(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_u32(ret: *mut string, mut val: u32) { PrintToString_u32(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_u64(ret: *mut string, mut val: u64) { PrintToString_u64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_usize(ret: *mut string, mut val: usize) { PrintToString_usize(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_void_ptr(ret: *mut string, mut val: *mut rt::c_void) {
    PrintToString_void_ptr(ret, &raw mut val);
}

// Build the error message string.  This is separate from the "Impl"
// function template because it is not performance critical and so can
// be out of line, while the "Impl" code should be inline. Caller
// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn MakeCheckOpString_const_void_ptr_const_void_ptr(
    lhs: *const rt::c_void,
    rhs: *const rt::c_void,
    msg: *const i8,
) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_const_void_ptr(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_const_void_ptr(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i32_i32(lhs: i32, rhs: i32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_i32(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_i32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i64_i64(lhs: i64, rhs: i64, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_i64(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_i64(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_isize_isize(lhs: isize, rhs: isize, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_isize(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_isize(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u32_u32(lhs: u32, rhs: u32, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_u32(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_u32(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u64_u64(lhs: u64, rhs: u64, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_u64(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_u64(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_usize(lhs: usize, rhs: usize, msg: *const i8) -> *mut string {
    let kLhsIsPrintable: bool = true;
    let kRhsIsPrintable: bool = true;
    rt::large!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        let mut tmp_lhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(&raw mut tmp_lhs_str);
        let mut tmp_rhs_str = rt::room!(string);
        string::ctor(&raw mut tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(&raw mut tmp_rhs_str);
        {
            rt::temp!(t_1, string);
            PrintCheckOperand_usize(t_1.p(), lhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_lhs_str, t_1.live())
        };
        {
            rt::temp!(t_2, string);
            PrintCheckOperand_usize(t_2.p(), rhs);
            string::__Cr_op_assign_string_ref_7549b(&raw mut tmp_rhs_str, t_2.live())
        };
        let lhs_str: string_view = if kLhsIsPrintable {
            string::to_string_view(&raw const tmp_lhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let rhs_str: string_view = if kRhsIsPrintable {
            string::to_string_view(&raw const tmp_rhs_str)
        } else {
            string_view { __data_: c"<unprintable>".as_ptr(), __size_: 13 }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.__Cr_size_const_ed89c().max(rhs_str.__Cr_size_const_ed89c()) <= kMaxInlineLength {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" (".as_ptr()),
                            lhs_str,
                        ),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n   ".as_ptr()),
                            lhs_str,
                        ),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p_3 = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(always)]
pub unsafe fn CmpEQImpl_bool_bool(lhs: bool, rhs: bool) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_PageFreeingMode_PageFreeingMode(lhs: PageFreeingMode, rhs: PageFreeingMode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_void_ptr(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_void_ptr_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { !lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpLEImpl_const_void_ptr_const_void_ptr(lhs: *const rt::c_void, rhs: *const rt::c_void) -> bool {
    lhs <= rhs
}

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs >= 0 && lhs as u32 as usize == rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs <= 0 || lhs as u32 as usize <= rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpEQImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpNEImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpLEImpl_i32_usize(rhs, lhs) }

macro_rules! dcheck {
    ($condition:expr, $text:literal) => {};
}
pub(crate) use dcheck;

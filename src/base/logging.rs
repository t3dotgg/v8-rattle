// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.cc, src/base/logging.h

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream, ostream_vtable,
};
use crate::imports::{fflush, stderr, stdout};
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __tree_const_iterator};
use crate::lib::__utility::pair::pair;
use crate::lib::ctype::isprint;
use crate::lib::ios::{dec, hex, ios, ios_vtable};
use crate::lib::sstream::{ostringstream, ostringstream_vtable, stringbuf};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator};
use crate::opaque::__hash_value_type;
use crate::src::base::abort_mode::{
    ControlledCrashesAreHarmless, DcheckFailuresAreIgnored, FatalErrorsWithNoSecurityImpactShouldExit,
};
use crate::src::base::platform::platform::OS;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, PersistentBase};
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Weak, internal_Tagged_351e1, internal_Tagged_91371,
    internal_Tagged_c3d49, internal_Tagged_c7fbf,
};
use rt::offset_of;

pub static g_print_stack_trace: rt::Global<Option<unsafe fn()>> = rt::Global::new(None);

pub static g_dcheck_function: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> =
    rt::Global::new(Some(DefaultDcheckHandler));

pub static g_fatal_function: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> = rt::Global::new(None);

pub unsafe fn PrettyPrintChar(ret: *mut basic_string<i8>, ch: i32) {
    rt::local!(oss, ostringstream);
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
    // Instead of directly aborting here with a message, it could make sense to
    // call a global callback function that would then in turn call (the
    // equivalent of) V8::FatalProcessOutOfMemory. This way, calling this
    // function directly would not bypass any OOM handler installed by the
    // embedder. We might still want to keep a function like this though that
    // contains the fallback implementation if no callback has been installed.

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

pub unsafe fn PrintCheckOperand_i8_ptr(ret: *mut basic_string<i8>, cstr: *mut i8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8(ret: *mut basic_string<i8>, ch: i8) { PrettyPrintChar(ret, ch as i32); }

pub unsafe fn PrintCheckOperand_const_i8_ptr(ret: *mut basic_string<i8>, cstr: *const i8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_const_i8_ptr_141(ret: *mut basic_string<i8>, cstr: *const i8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8_ptr_141(ret: *mut basic_string<i8>, cstr: *mut i8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_i8_141(ret: *mut basic_string<i8>, ch: i8) { PrettyPrintChar(ret, ch as i32); }

pub unsafe fn PrintCheckOperand_const_u8_ptr(ret: *mut basic_string<i8>, cstr: *const u8) {
    PrintCheckOperand_const_void_ptr(ret, cstr as *const rt::c_void);
}

pub unsafe fn PrintCheckOperand_u8_ptr(ret: *mut basic_string<i8>, cstr: *mut u8) {
    PrintCheckOperand_void_ptr(ret, cstr as *mut rt::c_void);
}

pub unsafe fn PrintCheckOperand_u8(ret: *mut basic_string<i8>, ch: u8) { PrettyPrintChar(ret, ch as i32); }

/// FailureMessage is a stack allocated object which has a special marker field
/// at the start and at the end. This makes it possible to retrieve the embedded
/// message from the stack.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureMessage {
    pub start_marker_: usize,
    pub message_: [i8; FailureMessage::kMessageBufferSize as usize],
    pub end_marker_: usize,
}

impl FailureMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, format: *const i8, arguments: *mut __va_list_tag) {
        (*this).start_marker_ = Self::kStartMarker;
        (*this).end_marker_ = Self::kEndMarker;
        rt::memset_inline(&raw mut (*this).message_ as *mut rt::c_void, 0i32, rt::len(&raw const (*this).message_));
        OS::VSNPrintF(&raw mut (*this).message_[0], rt::len(&raw const (*this).message_), format, arguments);
    }

    pub const kStartMarker: usize = 0xdecade10;

    pub const kEndMarker: usize = 0xdecade11;

    pub const kMessageBufferSize: i32 = 512;
}

#[inline(never)]
pub unsafe fn V8_Fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    // Format the error message into a stack object for later retrieveal by the
    // crash processor.
    rt::local!(message, FailureMessage);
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
    // Print the error message.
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

/// These string constants are pattern-matched by fuzzers.
pub static kUnimplementedCodeMessage: rt::Const<*const i8> = rt::Const::new(c"unimplemented code".as_ptr());

pub static kUnreachableCodeMessage: rt::Const<*const i8> = rt::Const::new(c"unreachable code".as_ptr());

// UNREACHABLE is used both to mark areas of the code that should never be
// reached, and to guard against UB issues with the sandbox given an in-sandbox
// corruption.

// g++ versions <= 8 cannot use UNREACHABLE() in a constexpr function.
// TODO(miladfarca): Remove once all compilers handle this properly.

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
    ostringstream::dtor((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut ostringstream)
}
unsafe extern "C" fn CheckMessageStream_VTT_3(p0: *mut ios) {
    ostringstream::dtor((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut ostringstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut rt::c_void);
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
    CheckMessageStream::dtor((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut CheckMessageStream)
}
unsafe extern "C" fn CheckMessageStream_VTABLE_3(p0: *mut ios) {
    CheckMessageStream::dtor((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut CheckMessageStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut rt::c_void);
}
pub static CheckMessageStream_VTABLE: rt::Const<(
    rt::VTableOf<CheckMessageStream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(CheckMessageStream, base) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckMessageStream_vtable { destroy: CheckMessageStream_VTABLE_0, delete: CheckMessageStream_VTABLE_1 },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(CheckMessageStream, base) as isize)],
        offset_to_top: -(offset_of!(CheckMessageStream, base) as isize),
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: CheckMessageStream_VTABLE_2, delete: CheckMessageStream_VTABLE_3 },
    },
));

impl CheckMessageStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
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
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostringstream::dtor_base(this as *mut ostringstream, vtt.add(1));
    }
}

pub type OOMType = i32;
pub mod oom_type {
    /// We ran out of memory in the JavaScript heap.
    pub const kJavaScript: i32 = 0;
    /// The process ran out of memory.
    pub const kProcess: i32 = 1;
}

pub unsafe fn PrintToString_const_void_ptr(ret: *mut basic_string<i8>, ts: *mut *const rt::c_void) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_void_ptr(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_i32(ret: *mut basic_string<i8>, ts: *mut i32) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_i32(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_i64(ret: *mut basic_string<i8>, ts: *mut i64) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_i64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_isize(ret: *mut basic_string<i8>, ts: *mut isize) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_isize(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_u32(ret: *mut basic_string<i8>, ts: *mut u32) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_u32(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_u64(ret: *mut basic_string<i8>, ts: *mut u64) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_u64(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_usize(ret: *mut basic_string<i8>, ts: *mut usize) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_usize(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

pub unsafe fn PrintToString_void_ptr(ret: *mut basic_string<i8>, ts: *mut *mut rt::c_void) {
    rt::local!(oss, CheckMessageStream);
    CheckMessageStream::ctor(oss);
    let _oss = rt::guard(oss);
    ostream::op_shl_void_ptr(oss as *mut ostream, *ts);
    ostringstream::str__const(ret, oss as *const ostringstream);
}

/// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
/// except types explicitly specialized below.
pub unsafe fn PrintCheckOperand_const_void_ptr(ret: *mut basic_string<i8>, mut val: *const rt::c_void) {
    PrintToString_const_void_ptr(ret, &raw mut val);
}

pub unsafe fn PrintCheckOperand_i32(ret: *mut basic_string<i8>, mut val: i32) { PrintToString_i32(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_i64(ret: *mut basic_string<i8>, mut val: i64) { PrintToString_i64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_isize(ret: *mut basic_string<i8>, mut val: isize) {
    PrintToString_isize(ret, &raw mut val);
}

pub unsafe fn PrintCheckOperand_u32(ret: *mut basic_string<i8>, mut val: u32) { PrintToString_u32(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_u64(ret: *mut basic_string<i8>, mut val: u64) { PrintToString_u64(ret, &raw mut val); }

pub unsafe fn PrintCheckOperand_usize(ret: *mut basic_string<i8>, mut val: usize) {
    PrintToString_usize(ret, &raw mut val);
}

pub unsafe fn PrintCheckOperand_void_ptr(ret: *mut basic_string<i8>, mut val: *mut rt::c_void) {
    PrintToString_void_ptr(ret, &raw mut val);
}

/// Build the error message string.  This is separate from the "Impl"
/// function template because it is not performance critical and so can
/// be out of line, while the "Impl" code should be inline. Caller
/// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn MakeCheckOpString_const_void_ptr_const_void_ptr(
    lhs: *const rt::c_void,
    rhs: *const rt::c_void,
    msg: *const i8,
) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_const_void_ptr(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_const_void_ptr(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i32_i32(lhs: i32, rhs: i32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_i32(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_i32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_i64_i64(lhs: i64, rhs: i64, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_i64(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_i64(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_isize_isize(lhs: isize, rhs: isize, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_isize(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_isize(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u32_u32(lhs: u32, rhs: u32, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_u32(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_u32(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_u64_u64(lhs: u64, rhs: u64, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_u64(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_u64(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_usize(lhs: usize, rhs: usize, msg: *const i8) -> *mut basic_string<i8> {
    let kLhsIsPrintable = true;
    let kRhsIsPrintable = true;
    rt::local!(ss, CheckMessageStream);
    CheckMessageStream::ctor(ss);
    let _ss = rt::guard(ss);
    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, msg);
    {
        rt::local!(tmp_lhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_lhs_str);
        let _tmp_lhs_str = rt::guard(tmp_lhs_str);
        rt::local!(tmp_rhs_str, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp_rhs_str);
        let _tmp_rhs_str = rt::guard(tmp_rhs_str);
        {
            rt::temp!(t_1, basic_string<i8>);
            PrintCheckOperand_usize(t_1.p(), lhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_lhs_str, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintCheckOperand_usize(t_2.p(), rhs);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(tmp_rhs_str, t_2.live());
        }
        let lhs_str: basic_string_view<i8, char_traits_i8> = if kLhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_lhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let rhs_str: basic_string_view<i8, char_traits_i8> = if kRhsIsPrintable {
            <basic_string<i8>>::to_string_view(tmp_rhs_str)
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<unprintable>".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            }
        };
        let kMaxInlineLength: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= kMaxInlineLength {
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
    let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    ostringstream::str__const(p_3, ss as *const ostringstream);
    p_3
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_5d25d<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize(lhs: u32, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_d44c1(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_1ec8d<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs as *mut U == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_2232d<T: Copy, U: Copy>(lhs: *mut T, rhs: *const U) -> bool {
    lhs as *const U == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_bool_bool(lhs: bool, rhs: bool) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_i32_424(lhs: i8, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16(lhs: u16, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_c67f9<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_cac85<T: Copy>(
    lhs: __tree_const_iterator<T, *mut __Cr___tree_node_c55ed<T, T>>,
    rhs: __tree_const_iterator<T, *mut __Cr___tree_node_c55ed<T, T>>,
) -> bool {
    __Cr_op_eq_T_T_750d1::<T, __Cr___tree_node_c55ed<T, T>>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_314c1<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_c3c0b<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_83201<T: Copy>(lhs: *const Global<T>, rhs: *const Local<T>) -> bool {
    PersistentBase::<T>::op_eq_125(lhs as *const PersistentBase<T>, rhs)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_904f3<T: Copy>(lhs: *const T, rhs: *mut T) -> bool { lhs == rhs as *const T }

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_8b9dd<T: Copy, U: Copy>(lhs: *const Local<T>, rhs: *const Local<U>) -> bool {
    Local::<T>::op_eq::<U>(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_b8453<T: Copy, U: Copy>(lhs: *const Local<T>, rhs: *const Local<U>) -> bool {
    Local::<T>::op_eq::<U>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_b3773<T: Copy, U: Copy>(lhs: *const T, rhs: *mut U) -> bool {
    lhs == rhs as *const T
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_4928f<T: Copy>(lhs: TNode<T>, rhs: TNode<T>) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn CmpEQImpl_Node_ptr<T: Copy>(lhs: TNode<T>, rhs: *mut Node) -> bool { lhs.to_Node_ptr() == rhs }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_f7a63<T: Copy, U: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: internal_Tagged_c3d49<U>,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_f628d<T: Copy, U: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: internal_Tagged_c3d49<U>,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn CmpEQImpl_T_Tagged_HeapObject_ref_424<T: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: Tagged_HeapObject,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_74a09<T: Copy, U: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: internal_Tagged_c3d49<U>,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97<T: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: Tagged_Object,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_HeapObject_ref_T_424<T: Copy>(
    lhs: Tagged_HeapObject,
    rhs: internal_Tagged_c3d49<T>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_Tagged_Object_ref_424_242ab<T: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: Tagged_Object,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_Tagged_Object_ref_T_424_497c1<T: Copy>(
    lhs: Tagged_Object,
    rhs: internal_Tagged_c3d49<T>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_Tagged_Object_ref_T_424_c2ac7<T: Copy>(
    lhs: Tagged_Object,
    rhs: internal_Tagged_c3d49<T>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_Tagged_Object_ref_T_424_fe81d<T: Copy>(
    lhs: Tagged_Object,
    rhs: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_Tagged_Object_ref_424_636df<T: Copy>(
    lhs: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    rhs: Tagged_Object,
) -> bool {
    lhs.base.base.base.op_eq::<1>(rhs.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_7c839<T: Copy, U: Copy>(
    lhs: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    rhs: internal_Tagged_c3d49<U>,
) -> bool {
    lhs.base.base.base.op_eq::<1>(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_MaybeObject_ref<T: Copy>(
    lhs: Tagged_MaybeObject,
    rhs: internal_Tagged_91371<Weak<T>>,
) -> bool {
    lhs.base.op_eq::<0>(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_62d8f<T: Copy, U: Copy>(
    lhs: internal_Tagged_351e1<T>,
    rhs: internal_Tagged_c3d49<U>,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_100d3(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_a67a9<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_52daf(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_a50cb(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_d0d1d(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_T_424<T: Copy>(lhs: *mut rt::c_void, rhs: *mut T) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_T_mutrtcvoid_424<T: Copy>(lhs: *mut T, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_77f3f<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs as *mut U == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_16181(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_88ed3(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_ff5e1<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_eb435(lhs: u16, rhs: u16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_d4273(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_2e9a3(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_cba87(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_3247d(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_b1995(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_870b5(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_6562b(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_d2581(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_acb25<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs == rhs as *mut T }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_T_424_b1ce5<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_fn<T: Copy>(lhs: Option<T>, rhs: Option<T>) -> bool {
    rt::fn_address(lhs) == rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_void_ptr(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i8(lhs: i8, rhs: i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_d23ed<T: Copy, U: Copy>(
    lhs: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    rhs: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    !__Cr_op_eq_T_T_7a4cb::<T, U>(lhs, rhs)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_82545<T: Copy>(lhs: *const Local<T>, rhs: *const Local<T>) -> bool {
    Local::<T>::op_ne(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_42c5b<T: Copy>(
    lhs: internal_Tagged_c3d49<T>,
    rhs: internal_Tagged_c3d49<T>,
) -> bool {
    lhs.base.base.op_ne::<1>(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn CmpNEImpl_Tagged_Object_ref<T: Copy>(lhs: Tagged_Object, rhs: internal_Tagged_c3d49<T>) -> bool {
    lhs.base.op_ne::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_71631<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_f95b9(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_5d83d<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_954ef(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_301d5(lhs: i32, rhs: i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_6be21(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_e82cf(lhs: u8, rhs: u8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_f2b8f(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn base_CmpNEImpl_T_T_425_a9825<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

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
pub unsafe fn CmpLEImpl(lhs: u16, rhs: u16) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl(lhs: i32, rhs: i32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl(lhs: u8, rhs: u8) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_usize(lhs: usize, rhs: usize) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_u8_443(lhs: i8, rhs: u8) -> bool { lhs >= 0 && lhs as u8 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_u32_443(lhs: i8, rhs: u32) -> bool { lhs >= 0 && lhs as u8 as u32 == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i32_T_443_64a3b(lhs: i32, rhs: u32) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs >= 0 && lhs as u32 as usize == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i32_T_443_fb101(lhs: i32, rhs: u16) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_i32_T_443_090a5(lhs: i32, rhs: u32) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize(lhs: isize, rhs: u32) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs <= 0 || lhs as u32 as usize <= rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpEQImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32(lhs: u32, rhs: i8) -> bool { CmpEQImpl_i8_u32_443(rhs, lhs) }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_i32_455_c5fa3(lhs: u32, rhs: i32) -> bool { base_CmpEQImpl_i32_T_443_64a3b(rhs, lhs) }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_T_i32_455_d27ad(lhs: u16, rhs: i32) -> bool { base_CmpEQImpl_i32_T_443_fb101(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpNEImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpLEImpl_i32_usize(rhs, lhs) }

macro_rules! check {
    ($condition:expr, $text:literal) => {
        if !$condition {
            crate::src::base::logging::V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!($text.as_ptr()));
        }
    };
}
pub(crate) use check;

macro_rules! dcheck {
    ($condition:expr, $text:literal) => {};
}
pub(crate) use dcheck;

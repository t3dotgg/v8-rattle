// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.cc, src/base/logging.h

use crate::builtin::__va_list_tag;
use crate::imports::{fflush, stderr, stdout};
use crate::lib::algorithm::{CallWithLhs, __equal_to};
use crate::lib::ctype::isprint;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::ios::{IosVtable, dec, hex, ios};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{OstreamVtable, ostream, print_i8, print_str, print_string_view};
use crate::lib::sstream::{OstringstreamVtable, ostringstream, stringbuf};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, eq_tree_const_iterator};
use crate::lib::unordered_map::{__hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::{eq_3, vector};
use crate::opaque::__hash_value_type;
use crate::src::base::flags;
use crate::src::base::abort_mode::{
    controlled_crashes_are_harmless, dcheck_failures_are_ignored, fatal_errors_with_no_security_impact_should_exit,
};
use crate::src::base::bounded_page_allocator::PageFreeingMode;
use crate::src::base::macros::arraysize;
use crate::src::base::platform::platform::OS;
use rt::offset_of;
use std::ptr;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::src::base::logging::{
    cmp_eq_impl_context_id, cmp_eq_impl_instance_type, cmp_eq_impl_ir_opcode_value,
};
#[cfg(feature = "testing")]
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_f64_i32, cmp_eq_impl_f64_u32, cmp_eq_impl_smi_smi};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestEnum2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_context_field, cmp_eq_impl_heap_object_heap_object, cmp_eq_impl_i16, cmp_eq_impl_i8_i8,
    cmp_eq_impl_test_enum2, cmp_eq_impl_u8_i16, cmp_eq_impl_u8_isize, cmp_le_impl_isize, cmp_lt_impl_i32,
    cmp_lt_impl_i8, cmp_ne_impl_heap_object, cmp_ne_impl_object_object, cmp_ne_impl_smi,
};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_parser;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::{
    cmp_eq_impl_isize, cmp_eq_impl_object_object, cmp_eq_impl_u8_u8, cmp_le_impl_f32, cmp_le_impl_f64,
    cmp_le_impl_i32_u16, cmp_le_impl_i32_u32, cmp_le_impl_i32_u8, cmp_lt_impl_i32_context_field, cmp_lt_impl_i32_u32,
    cmp_lt_impl_i32_usize,
};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::ContextField;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedObject};
#[cfg(feature = "v8")]
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::HeapObjectReferenceType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::PersistentBase;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::opcodes::IrOpcodeValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{ReadOnly, TaggedHeapObject, TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedWeak, Weak};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::MaybeObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::ContextId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest::CmpNeImpl;

macro_rules! fatal {
    ($text:literal) => {
        rt::fatal!(crate::src::base::logging::v8_fatal, $text)
    };
    ($a:expr, $a_2:expr) => {
        crate::src::base::logging::v8_fatal($a, rt::va!($a_2))
    };
    ($t:ident, $a:expr, $a_2:expr) => {{
        rt::temp!($t, crate::lib::string::string);
        crate::src::base::logging::v8_fatal($a, rt::va!($a_2))
    }};
}
pub(crate) use fatal;

/// These string constants are pattern-matched by fuzzers.
pub static UNIMPLEMENTED_CODE_MESSAGE: rt::Const<*const i8> = rt::Const::new(c"unimplemented code".as_ptr());

pub static UNREACHABLE_CODE_MESSAGE: rt::Const<*const i8> = rt::Const::new(c"unreachable code".as_ptr());

macro_rules! unimplemented {
    () => {
        crate::src::base::logging::fatal_no_security_impact(
            *crate::src::base::logging::UNIMPLEMENTED_CODE_MESSAGE.p(),
            rt::va!(),
        )
    };
}
pub(crate) use unimplemented;

// UNREACHABLE is used both to mark areas of the code that should never be
// reached, and to guard against UB issues with the sandbox given an in-sandbox
// corruption.
macro_rules! unreachable {
    () => {
        rt::fatal!(crate::src::base::logging::v8_fatal, c"unreachable code")
    };
}
pub(crate) use unreachable;

// UNREACHABLE is used both to mark areas of the code that should never be
// reached, and to guard against UB issues with the sandbox given an in-sandbox
// corruption.

// g++ versions <= 8 cannot use UNREACHABLE() in a constexpr function.
// TODO(miladfarca): Remove once all compilers handle this properly.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageStream {
    pub vptr: *const rt::Table,
    pub __sb: stringbuf,
    pub base: ios,
}

impl CheckMessageStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, CHECK_MESSAGE_STREAM_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostringstream::construct_base(this as *mut ostringstream, vtt.add(1));
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, CHECK_MESSAGE_STREAM_VTT.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostringstream::destroy_base(this as *mut ostringstream, vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMessageStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut CheckMessageStream),
    pub delete: unsafe extern "C" fn(*mut CheckMessageStream),
}

impl rt::Destroy for CheckMessageStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckMessageStream) { CheckMessageStream::destroy(this) }
}

unsafe extern "C" fn check_message_stream_vtt_destroy(p0: *mut ostringstream) { ostringstream::destroy(p0) }
unsafe extern "C" fn check_message_stream_vtt_delete(p0: *mut ostringstream) {
    ostringstream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn check_message_stream_vtt_destroy_2(p0: *mut ios) {
    ostringstream::destroy((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut ostringstream)
}
unsafe extern "C" fn check_message_stream_vtt_delete_2(p0: *mut ios) {
    ostringstream::destroy((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut ostringstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ostringstream, base)) as *mut rt::c_void);
}
unsafe extern "C" fn check_message_stream_vtt_destroy_3(p0: *mut ostream) { ostream::destroy(p0) }
unsafe extern "C" fn check_message_stream_vtt_delete_3(p0: *mut ostream) {
    ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn check_message_stream_vtt_destroy_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(112) as *mut ostream)
}
unsafe extern "C" fn check_message_stream_vtt_delete_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(112) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(112) as *mut rt::c_void);
}
static CHECK_MESSAGE_STREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<OstringstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [112],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstringstreamVtable {
            destroy: check_message_stream_vtt_destroy,
            delete: check_message_stream_vtt_delete,
        },
    },
    rt::VTableOf {
        offsets: [-112],
        offset_to_top: -112,
        type_info: ptr::null(),
        slots: IosVtable { destroy: check_message_stream_vtt_destroy_2, delete: check_message_stream_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [112],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: check_message_stream_vtt_destroy_3, delete: check_message_stream_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-112],
        offset_to_top: -112,
        type_info: ptr::null(),
        slots: IosVtable { destroy: check_message_stream_vtt_destroy_4, delete: check_message_stream_vtt_delete_4 },
    },
));
pub static CHECK_MESSAGE_STREAM_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    rt::table!(CHECK_MESSAGE_STREAM_VTABLE),
    rt::table!(CHECK_MESSAGE_STREAM_VTT_TABLES),
    rt::table!(CHECK_MESSAGE_STREAM_VTT_TABLES, 2),
    rt::table!(CHECK_MESSAGE_STREAM_VTT_TABLES, 3),
    rt::table!(CHECK_MESSAGE_STREAM_VTT_TABLES, 1),
    rt::table!(CHECK_MESSAGE_STREAM_VTABLE, 1),
]);

unsafe extern "C" fn check_message_stream_vtable_destroy(p0: *mut CheckMessageStream) {
    CheckMessageStream::destroy(p0)
}
unsafe extern "C" fn check_message_stream_vtable_delete(p0: *mut CheckMessageStream) {
    CheckMessageStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn check_message_stream_vtable_destroy_2(p0: *mut ios) {
    CheckMessageStream::destroy((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut CheckMessageStream)
}
unsafe extern "C" fn check_message_stream_vtable_delete_2(p0: *mut ios) {
    CheckMessageStream::destroy((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut CheckMessageStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CheckMessageStream, base)) as *mut rt::c_void);
}
pub static CHECK_MESSAGE_STREAM_VTABLE: rt::Const<(
    rt::VTableOf<CheckMessageStreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(CheckMessageStream, base) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckMessageStreamVtable {
            destroy: check_message_stream_vtable_destroy,
            delete: check_message_stream_vtable_delete,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(CheckMessageStream, base) as isize)],
        offset_to_top: -(offset_of!(CheckMessageStream, base) as isize),
        type_info: ptr::null(),
        slots: IosVtable {
            destroy: check_message_stream_vtable_destroy_2,
            delete: check_message_stream_vtable_delete_2,
        },
    },
));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OOMType {
    /// We ran out of memory in the JavaScript heap.
    JavaScript,
    /// The process ran out of memory.
    Process,
}

// CHECK dies with a fatal error if condition is not true.  It is *not*
// controlled by DEBUG, so the check will be executed regardless of
// compilation mode.
//
// We make sure CHECK et al. always evaluates their arguments, as
// doing CHECK(FunctionWithSideEffect()) is a common idiom.
macro_rules! check_with_msg {
    ($condition:expr, $text:literal) => {
        rt::check!($condition, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_with_msg;

macro_rules! check_with_msg_2 {
    ($condition:expr, $message:expr) => {
        if !$condition {
            crate::src::base::logging::v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!($message));
        }
    };
}
pub(crate) use check_with_msg_2;

macro_rules! check {
    ($condition:expr, $text:literal) => {
        rt::check!($condition, crate::src::base::logging::v8_fatal, $text);
    };
    () => {
        rt::check!(crate::src::objects::tagged_impl::IS_FULL, crate::src::base::logging::v8_fatal, c"kIsFull");
    };
    ($condition:expr) => {
        // Unsupported.
        rt::check!($condition, crate::src::base::logging::v8_fatal, c"!NodeProperties::IsTyped(var_array[i])");
    };
}
pub(crate) use check;

macro_rules! check_2 {
    ($condition:expr, $text:literal) => {
        rt::check!(!$condition.is_null(), crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_2;

#[cfg(feature = "v8")]
macro_rules! check_3 {
    ($condition:expr, $text:literal) => {
        rt::check!($condition.to_value(), crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_3;

macro_rules! check_4 {
    ($condition:expr, $text:literal) => {
        rt::check!($condition != 0, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_4;

pub unsafe fn print_to_string<Ts0: Copy>(ret: *mut string, ts: *mut Ts0)
where
    ostream: Shl<Ts0>,
{
    rt::object!(oss = CheckMessageStream::construct());
    <ostream as Shl<Ts0>>::shl(oss as *mut ostream, *ts);
    ostringstream::str(ret, oss as *const ostringstream);
}

pub unsafe fn print_to_string_void(ret: *mut string, ts: *mut *mut rt::c_void) {
    rt::object!(oss = CheckMessageStream::construct());
    ostream::shl_void(oss as *mut ostream, *ts);
    ostringstream::str(ret, oss as *const ostringstream);
}

pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut ostream, __pf: T) -> *mut ostream;
}

/// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
/// except types explicitly specialized below.
pub unsafe fn print_check_operand<T: Copy>(ret: *mut string, mut val: T)
where
    ostream: Shl<T>,
{
    print_to_string(ret, &raw mut val);
}

pub unsafe fn print_check_operand_void(ret: *mut string, mut val: *mut rt::c_void) {
    print_to_string_void(ret, &raw mut val);
}

rt::forward!(*mut string as PrintCheckOperand<*const rt::c_void>: print_check_operand(ret: Self, val: *const rt::c_void) = print_check_operand::<*const rt::c_void>);
rt::forward!(*mut string as PrintCheckOperand<f64>: print_check_operand(ret: Self, val: f64) = print_check_operand::<f64>);
rt::forward!(*mut string as PrintCheckOperand<i32>: print_check_operand(ret: Self, val: i32) = print_check_operand::<i32>);
rt::forward!(*mut string as PrintCheckOperand<i64>: print_check_operand(ret: Self, val: i64) = print_check_operand::<i64>);
rt::forward!(*mut string as PrintCheckOperand<isize>: print_check_operand(ret: Self, val: isize) = print_check_operand::<isize>);
rt::forward!(*mut string as PrintCheckOperand<u32>: print_check_operand(ret: Self, val: u32) = print_check_operand::<u32>);
rt::forward!(*mut string as PrintCheckOperand<u64>: print_check_operand(ret: Self, val: u64) = print_check_operand::<u64>);
rt::forward!(*mut string as PrintCheckOperand<usize>: print_check_operand(ret: Self, val: usize) = print_check_operand::<usize>);

pub trait PrintCheckOperand<T>: Sized {
    unsafe fn print_check_operand(ret: *mut string, val: T);
}

/// Build the error message string.  This is separate from the "Impl"
/// function template because it is not performance critical and so can
/// be out of line, while the "Impl" code should be inline. Caller
/// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn make_check_op_string<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs, msg: *const i8) -> *mut string
where
    *mut string: PrintCheckOperand<Lhs> + PrintCheckOperand<Rhs>,
{
    let lhs_is_printable = true;
    let rhs_is_printable = true;
    rt::object!(ss = CheckMessageStream::construct());
    print_str(ss as *mut ostream, msg);
    {
        rt::scoped!(string, tmp_lhs_str = string::new());
        rt::scoped!(string, tmp_rhs_str = string::new());
        {
            rt::temp!(t, string);
            <*mut string as PrintCheckOperand<Lhs>>::print_check_operand(t.p(), lhs);
            string::assign_move(&raw mut tmp_lhs_str, t.live());
        }
        {
            rt::temp!(t, string);
            <*mut string as PrintCheckOperand<Rhs>>::print_check_operand(t.p(), rhs);
            string::assign_move(&raw mut tmp_rhs_str, t.live());
        }
        let lhs_str: string_view = if lhs_is_printable {
            string::to_basic_string_view(&raw const tmp_lhs_str)
        } else {
            string_view::of(c"<unprintable>")
        };
        let rhs_str: string_view = if rhs_is_printable {
            string::to_basic_string_view(&raw const tmp_rhs_str)
        } else {
            string_view::of(c"<unprintable>")
        };
        let max_inline_length: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= max_inline_length {
            print_str(
                print_string_view(
                    print_str(
                        print_string_view(print_str(ss as *mut ostream, c" (".as_ptr()), lhs_str),
                        c" vs. ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c")".as_ptr(),
            );
        } else {
            print_str(
                print_string_view(
                    print_str(
                        print_string_view(print_str(ss as *mut ostream, c"\n   ".as_ptr()), lhs_str),
                        c"\n vs.\n   ".as_ptr(),
                    ),
                    rhs_str,
                ),
                c"\n".as_ptr(),
            );
        }
    }
    let p = rt::operator_new(size_of::<string>()) as *mut string;
    ostringstream::str(p, ss as *const ostringstream);
    p
}

pub trait Eq<T>: Sized {
    unsafe fn eq(this: *const Self, other: T) -> bool;
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_ptr<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_ptr_2<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs as *mut U == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_bool(lhs: bool, rhs: bool) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8(lhs: i8, rhs: i32) -> bool { lhs as i32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16(lhs: u16, rhs: u32) -> bool { lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_6<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_tree_const_iterator<T: Copy>(
    lhs: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    rhs: __tree_const_iterator<T, *mut __tree_node<T, T>>,
) -> bool {
    eq_tree_const_iterator(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_15<T: Copy, U: Copy>(lhs: T, rhs: T) -> bool
where
    T: EqString<U>,
{
    <T as EqString<U>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_9<T: Copy, U: Copy>(lhs: *const optional<T>, rhs: *const U) -> bool
where
    *const optional<T>: EqWithValue<U>,
{
    <*const optional<T> as EqWithValue<U>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_8<T: Copy, U: Copy, V: Copy>(lhs: T, rhs: T) -> bool
where
    T: EqWithLhs<U, V>,
{
    <T as EqWithLhs<U, V>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_vector<T: Copy>(
    lhs: *const vector<T, allocator<T>>,
    rhs: *const vector<T, allocator<T>>,
) -> bool
where
    __equal_to: CallWithLhs<*const T, *const T, bool, T, T>,
{
    eq_3(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_13<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_ptr_3<T: Copy>(lhs: *const T, rhs: *const T) -> bool { lhs == rhs }

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_global<T: Copy>(lhs: *const Global<T>, rhs: *const Local<T>) -> bool {
    PersistentBase::eq_local(lhs as *const PersistentBase<T>, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_9<T: Copy>(lhs: *const T, rhs: *mut T) -> bool { lhs == rhs as *const T }

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_local<T: Copy, U: Copy>(lhs: *const Local<T>, rhs: *const Local<U>) -> bool {
    Local::eq(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_local_2<T: Copy, U: Copy>(lhs: *const Local<T>, rhs: *const Local<U>) -> bool {
    Local::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_7<T: Copy, U: Copy>(lhs: *const T, rhs: U) -> bool
where
    T: Eq<U>,
{
    <T as Eq<U>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_3<T: Copy, U: Copy>(lhs: *const T, rhs: *mut U) -> bool { lhs == rhs as *const T }

#[inline(always)]
pub unsafe fn cmp_eq_impl_12<T: Copy>(lhs: T, rhs: T) -> bool
where
    T: flags::Eq<T>,
{
    <T as flags::Eq<T>>::eq(lhs, rhs)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_14<T: Copy, U: Copy>(lhs: StrongAlias<T, U>, rhs: StrongAlias<T, U>) -> bool
where
    StrongAlias<T, U>: EqWithLhs<T, U>,
{
    <StrongAlias<T, U> as EqWithLhs<T, U>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_4<T: Copy, U: Copy>(lhs: T, rhs: U) -> bool
where
    T: flags::Eq<U>,
{
    <T as flags::Eq<U>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_3<T: Copy>(lhs: T, rhs: T) -> bool
where
    T: flags::Eq<T>,
{
    <T as flags::Eq<T>>::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_16<T: Copy>(lhs: T, rhs: T) -> bool
where
    T: flags::Eq<T>,
{
    <T as flags::Eq<T>>::eq(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_t_node_t_node<T: Copy>(lhs: TNode<T>, rhs: TNode<T>) -> bool {
    lhs.to_node_ptr() == rhs.to_node_ptr()
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_t_node_node<T: Copy>(lhs: TNode<T>, rhs: *mut Node) -> bool { lhs.to_node_ptr() == rhs }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged<T: Copy, U: Copy>(lhs: Tagged<T>, rhs: Tagged<U>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged_tagged<T: Copy, U: Copy>(lhs: Tagged<T>, rhs: Tagged<U>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged_heap_object<T: Copy>(lhs: Tagged<T>, rhs: TaggedHeapObject) -> bool {
    lhs.base.base.eq(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged_tagged_2<T: Copy, U: Copy>(lhs: Tagged<T>, rhs: Tagged<U>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged_object_2<T: Copy>(lhs: Tagged<T>, rhs: TaggedObject) -> bool {
    lhs.base.base.eq(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object<T: Copy>(lhs: TaggedHeapObject, rhs: Tagged<T>) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_tagged_object<T: Copy>(lhs: Tagged<T>, rhs: TaggedObject) -> bool {
    lhs.base.base.eq(rhs.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_object_2<T: Copy>(lhs: TaggedObject, rhs: Tagged<T>) -> bool { lhs.base.eq(rhs.base.base) }

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_object<T: Copy>(lhs: TaggedObject, rhs: Tagged<T>) -> bool { lhs.base.eq(rhs.base.base) }

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_read_only_object<T: Copy>(
    lhs: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    rhs: TaggedObject,
) -> bool {
    lhs.base.base.base.eq(rhs.base)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_read_only_tagged<T: Copy, U: Copy>(
    lhs: TaggedReadOnly<ReadOnly<T>, Tagged<T>>,
    rhs: Tagged<U>,
) -> bool {
    lhs.base.base.base.eq(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_maybe_object<T: Copy>(
    lhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    rhs: TaggedWeak<Weak<T>>,
) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_eq_impl_union<T: Copy, U: Copy>(lhs: TaggedUnion<T>, rhs: Tagged<U>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_mutrtcvoid<T: Copy>(lhs: *mut rt::c_void, rhs: *mut T) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_mutrtcvoid<T: Copy>(lhs: *mut T, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_2<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs as *mut U == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_10(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_5<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: usize, rhs: usize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_11(lhs: u16, rhs: u16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_2(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_page_freeing_mode(lhs: PageFreeingMode, rhs: PageFreeingMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_5(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_6<T: Copy>(lhs: *mut T, rhs: *const T) -> bool { lhs as *const T == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_7<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs == rhs as *mut T }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_4<T: Copy, U: Copy>(lhs: *mut T, rhs: *mut U) -> bool { lhs == rhs as *mut T }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_8<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_fn<T: Copy>(lhs: Option<T>, rhs: Option<T>) -> bool {
    rt::fn_address(lhs) == rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_void(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { lhs == rhs }

pub trait EqWithLhs<TagType, UnderlyingType>: Sized {
    unsafe fn eq(lhs: Self, rhs: Self) -> bool;
}

pub trait EqString<_Iter>: Sized {
    unsafe fn eq(p1: Self, p2: Self) -> bool;
}

pub trait EqWithValue<T>: Sized {
    unsafe fn eq(__x: Self, __y: *const T) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObject as atomic_load_store_codegen_unittest::CmpEqImpl<*const TaggedHeapObject>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_heap_object_heap_object);
#[cfg(feature = "v8")]
rt::forward!(TaggedObject as atomic_load_store_codegen_unittest::CmpEqImpl<*const TaggedObject>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_object_object);
#[cfg(feature = "tests")]
rt::forward!(TaggedSmi as atomic_load_store_codegen_unittest::CmpEqImpl<*const TaggedSmi>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_smi_smi);
#[cfg(feature = "testing")]
rt::forward!(f64 as CmpEqImpl<f64>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_f64);
#[cfg(feature = "tests")]
rt::forward!(f64 as wasm_run_utils::CmpEqImpl<i32>: cmp_eq_impl(lhs: Self, rhs: i32) -> bool = cmp_eq_impl_f64_i32);
#[cfg(feature = "tests")]
rt::forward!(f64 as wasm_run_utils::CmpEqImpl<u32>: cmp_eq_impl(lhs: Self, rhs: u32) -> bool = cmp_eq_impl_f64_u32);
#[cfg(feature = "testing")]
rt::forward!(f32 as CmpEqImpl<f32>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_f32);
rt::forward!(i32 as CmpEqImpl<i32>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_i32);
#[cfg(feature = "v8")]
rt::forward!(isize as CmpEqImpl<isize>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_isize);
#[cfg(feature = "unittests")]
rt::forward!(i16 as CmpEqImpl<i16>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_i16);
#[cfg(feature = "unittests")]
rt::forward!(i8 as CmpEqImpl<i8>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_i8_i8);
#[cfg(feature = "v8")]
rt::forward!(u8 as CmpEqImpl<u8>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_u8_u8);

impl CmpEqImpl<u32> for u32 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Self) -> bool { cmp_eq_impl_10(lhs, rhs) }
}

rt::forward!(usize as CmpEqImpl<usize>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_usize);

impl CmpEqImpl<u16> for u16 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Self) -> bool { cmp_eq_impl_11(lhs, rhs) }
}

rt::forward!(*mut rt::c_void as CmpEqImpl<*mut rt::c_void>: cmp_eq_impl(lhs: Self, rhs: Self) -> bool = cmp_eq_impl_void);

#[inline(always)]
pub unsafe fn cmp_ne_impl_i8(lhs: i8, rhs: i8) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_2<T: Copy, U: Copy>(lhs: T, rhs: T) -> bool
where
    T: NeWithValue<U>,
{
    <T as NeWithValue<U>>::ne(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_hash_value_type<T: Copy, U: Copy>(
    lhs: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    rhs: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    !eq_hash_const_iterator(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_5<T: Copy, U: Copy>(lhs: T, rhs: T) -> bool
where
    T: EqString<U>,
{
    !<T as EqString<U>>::eq(lhs, rhs)
}

#[cfg(feature = "cctest")]
#[inline(always)]
pub unsafe fn cmp_ne_impl_local<T: Copy>(lhs: *const Local<T>, rhs: *const Local<T>) -> bool { Local::ne(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl<T: Copy>(lhs: *const T, rhs: *const T) -> bool
where
    T: Ne,
{
    <T as Ne>::ne(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_ne_impl_tagged<T: Copy>(lhs: Tagged<T>, rhs: Tagged<T>) -> bool { lhs.base.base.ne(rhs.base.base) }

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn cmp_ne_impl_object<T: Copy>(lhs: TaggedObject, rhs: Tagged<T>) -> bool { lhs.base.ne(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_ptr<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_3(lhs: i32, rhs: i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_4(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_usize(lhs: usize, rhs: usize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_6<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_ptr_2<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_void(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { !lhs.is_null() }

pub trait Ne: Sized {
    unsafe fn ne(this: *const Self, other: *const Self) -> bool;
}

pub trait NeWithValue<_NodePtr>: Sized {
    unsafe fn ne(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(TaggedHeapObject as CmpNeImpl<*const TaggedHeapObject>: cmp_ne_impl(lhs: Self, rhs: Self) -> bool = cmp_ne_impl_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(TaggedObject as CmpNeImpl<*const TaggedObject>: cmp_ne_impl(lhs: Self, rhs: Self) -> bool = cmp_ne_impl_object_object);
#[cfg(feature = "unittests")]
rt::forward!(TaggedSmi as CmpNeImpl<*const TaggedSmi>: cmp_ne_impl(lhs: Self, rhs: Self) -> bool = cmp_ne_impl_smi);

#[inline(always)]
pub unsafe fn cmp_le_impl_void(lhs: *const rt::c_void, rhs: *const rt::c_void) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_i32(lhs: i32, rhs: i32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_usize(lhs: usize, rhs: usize) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: u16, rhs: u16) -> bool { lhs <= rhs }

#[cfg(feature = "v8")]
rt::forward!(f64 as type_parser::CmpLeImpl: cmp_le_impl(lhs: Self, rhs: Self) -> bool = cmp_le_impl_f64);
#[cfg(feature = "v8")]
rt::forward!(f32 as type_parser::CmpLeImpl: cmp_le_impl(lhs: Self, rhs: Self) -> bool = cmp_le_impl_f32);

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: i32, rhs: i32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_usize(lhs: usize, rhs: usize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl(lhs: usize, rhs: usize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl(lhs: i32, rhs: i32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_lhs_isize(lhs: isize, rhs: isize) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_lhs_usize(lhs: usize, rhs: usize) -> bool { lhs > rhs }

rt::forward!(i32 as CmpGtImpl: cmp_gt_impl(lhs: Self, rhs: Self) -> bool = cmp_gt_impl);

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8_u8(lhs: i8, rhs: u8) -> bool { lhs >= 0 && lhs as u8 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8_2(lhs: i8, rhs: u32) -> bool { lhs >= 0 && lhs as u8 as u32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_2(lhs: i32, rhs: u32) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs >= 0 && lhs as u32 as usize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_3(lhs: i32, rhs: u32) -> bool { lhs >= 0 && lhs as u32 == rhs }

impl CmpEqImplI8<u8> for i8 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: u8) -> bool { cmp_eq_impl_i8_u8(lhs, rhs) }
}

impl CmpEqImplI8<u32> for i8 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: u32) -> bool { cmp_eq_impl_i8_2(lhs, rhs) }
}

#[cfg(feature = "tests")]
rt::forward!(i32 as CmpEqImplI8<u8>: cmp_eq_impl(lhs: Self, rhs: u8) -> bool = logging::cmp_eq_impl_i32_2);

impl CmpEqImpl<u32> for i32 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: u32) -> bool { cmp_eq_impl_i32_2(lhs, rhs) }
}

rt::forward!(i32 as CmpEqImpl<usize>: cmp_eq_impl(lhs: Self, rhs: usize) -> bool = cmp_eq_impl_i32_usize);
#[cfg(feature = "unittests")]
rt::forward!(i32 as CmpEqImplI8<TestEnum2>: cmp_eq_impl(lhs: Self, rhs: TestEnum2) -> bool = cmp_eq_impl_test_enum2);
#[cfg(feature = "unittests")]
rt::forward!(i32 as CmpEqImplI8<ContextField>: cmp_eq_impl(lhs: Self, rhs: ContextField) -> bool = cmp_eq_impl_context_field);
#[cfg(feature = "cctest")]
rt::forward!(i32 as CmpEqImplI32<InstanceType>: cmp_eq_impl(lhs: Self, rhs: InstanceType) -> bool = cmp_eq_impl_instance_type);

impl CmpEqImplI32<u32> for i32 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: u32) -> bool { cmp_eq_impl_i32_3(lhs, rhs) }
}

#[cfg(feature = "cctest")]
rt::forward!(i64 as CmpEqImplI32<usize>: cmp_eq_impl(lhs: Self, rhs: usize) -> bool = crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_usize);
#[cfg(feature = "cctest")]
rt::forward!(isize as CmpEqImplI32<ContextId>: cmp_eq_impl(lhs: Self, rhs: ContextId) -> bool = cmp_eq_impl_context_id);
#[cfg(feature = "unittests")]
rt::forward!(isize as CmpEqImplI8<u8>: cmp_eq_impl(lhs: Self, rhs: u8) -> bool = cmp_eq_impl_u8_isize);
#[cfg(feature = "unittests")]
rt::forward!(i16 as CmpEqImplI8<u8>: cmp_eq_impl(lhs: Self, rhs: u8) -> bool = cmp_eq_impl_u8_i16);
#[cfg(feature = "unittests")]
rt::forward!(i16 as CmpEqImplI8<u16>: cmp_eq_impl(lhs: Self, rhs: u16) -> bool = crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u16);
#[cfg(feature = "cctest")]
rt::forward!(i16 as CmpEqImplI32<IrOpcodeValue>: cmp_eq_impl(lhs: Self, rhs: IrOpcodeValue) -> bool = cmp_eq_impl_ir_opcode_value);
#[cfg(feature = "unittests")]
rt::forward!(i32 as CmpLtImplU8<u8>: cmp_lt_impl(lhs: Self, rhs: u8) -> bool = cmp_lt_impl_i32);
#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLtImpl<u32>: cmp_lt_impl(lhs: Self, rhs: u32) -> bool = cmp_lt_impl_i32_u32);
#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLtImpl<usize>: cmp_lt_impl(lhs: Self, rhs: usize) -> bool = cmp_lt_impl_i32_usize);
#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLtImpl<ContextField>: cmp_lt_impl(lhs: Self, rhs: ContextField) -> bool = cmp_lt_impl_i32_context_field);
#[cfg(feature = "builtins")]
rt::forward!(isize as CmpLtImplU8<u32>: cmp_lt_impl(lhs: Self, rhs: u32) -> bool = crate::src::builtins::copies::src::base::logging::cmp_lt_impl);
#[cfg(feature = "unittests")]
rt::forward!(i8 as CmpLtImpl<u32>: cmp_lt_impl(lhs: Self, rhs: u32) -> bool = cmp_lt_impl_i8);

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_2(lhs: i32, rhs: usize) -> bool { lhs <= 0 || lhs as u32 as usize <= rhs }

#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLeImpl<u8>: cmp_le_impl(lhs: Self, rhs: u8) -> bool = cmp_le_impl_i32_u8);
#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLeImpl<u32>: cmp_le_impl(lhs: Self, rhs: u32) -> bool = cmp_le_impl_i32_u32);
rt::forward!(i32 as CmpLeImpl<usize>: cmp_le_impl(lhs: Self, rhs: usize) -> bool = cmp_le_impl_i32_2);
#[cfg(feature = "v8")]
rt::forward!(i32 as CmpLeImpl<u16>: cmp_le_impl(lhs: Self, rhs: u16) -> bool = cmp_le_impl_i32_u16);
#[cfg(feature = "unittests")]
rt::forward!(isize as CmpLeImpl<u8>: cmp_le_impl(lhs: Self, rhs: u8) -> bool = cmp_le_impl_isize);

pub trait CmpEqImplI8<Rhs>: Sized {
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Rhs) -> bool;
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32<Rhs: Copy>(lhs: i32, rhs: Rhs) -> bool
where
    i32: CmpEqImplI8<Rhs>,
{
    !<i32 as CmpEqImplI8<Rhs>>::cmp_eq_impl(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32_usize(lhs: i32, rhs: usize) -> bool { !cmp_eq_impl_i32_usize(lhs, rhs) }

pub trait CmpLeImpl<Rhs>: Sized {
    unsafe fn cmp_le_impl(lhs: Self, rhs: Rhs) -> bool;
}

#[inline(always)]
pub unsafe fn cmp_gt_impl_rhs<Rhs: Copy>(lhs: i32, rhs: Rhs) -> bool
where
    i32: CmpLeImpl<Rhs>,
{
    !<i32 as CmpLeImpl<Rhs>>::cmp_le_impl(lhs, rhs)
}

pub trait CmpLtImplU8<Rhs>: Sized {
    unsafe fn cmp_lt_impl(lhs: Self, rhs: Rhs) -> bool;
}

pub trait CmpLtImpl<Rhs>: Sized {
    unsafe fn cmp_lt_impl(lhs: Self, rhs: Rhs) -> bool;
}

#[inline(always)]
pub unsafe fn cmp_ge_impl_lhs<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs) -> bool
where
    Lhs: CmpLtImplU8<Rhs>,
{
    !<Lhs as CmpLtImplU8<Rhs>>::cmp_lt_impl(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ge_impl_i32<Rhs: Copy>(lhs: i32, rhs: Rhs) -> bool
where
    i32: CmpLtImpl<Rhs>,
{
    !<i32 as CmpLtImpl<Rhs>>::cmp_lt_impl(lhs, rhs)
}

pub trait CmpEqImpl<Rhs>: Sized {
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Rhs) -> bool;
}

pub trait CmpEqImplI32<Rhs>: Sized {
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Rhs) -> bool;
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_17<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs) -> bool
where
    Rhs: CmpEqImplI32<Lhs>,
{
    <Rhs as CmpEqImplI32<Lhs>>::cmp_eq_impl(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_18<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs) -> bool
where
    Rhs: CmpEqImplI8<Lhs>,
{
    <Rhs as CmpEqImplI8<Lhs>>::cmp_eq_impl(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_lhs<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpEqImpl<Lhs>,
{
    <i32 as CmpEqImpl<Lhs>>::cmp_eq_impl(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_usize_i32(lhs: usize, rhs: i32) -> bool { cmp_ne_impl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpLeImpl<Lhs>,
{
    cmp_gt_impl_rhs(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_le_impl_2<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs) -> bool
where
    Rhs: CmpLtImplU8<Lhs>,
{
    cmp_ge_impl_lhs(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_lhs<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpLtImpl<Lhs>,
{
    cmp_ge_impl_i32(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_gt_impl_lhs_i32<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpLtImpl<Lhs>,
{
    <i32 as CmpLtImpl<Lhs>>::cmp_lt_impl(rhs, lhs)
}

#[cfg(feature = "v8")]
rt::forward!(u32 as CmpGtImpl: cmp_gt_impl(lhs: Self, rhs: i32) -> bool = cmp_gt_impl_lhs_i32::<u32>);
#[cfg(feature = "v8")]
rt::forward!(usize as CmpGtImpl: cmp_gt_impl(lhs: Self, rhs: i32) -> bool = cmp_gt_impl_lhs_i32::<usize>);

#[inline(always)]
pub unsafe fn cmp_ge_impl_i32_usize(lhs: usize, rhs: i32) -> bool { cmp_le_impl_i32_2(rhs, lhs) }

#[inline(always)]
pub unsafe fn check_eq_impl<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs, msg: *const i8) -> *mut string
where
    Lhs: CmpEqImpl<Rhs>,
    *mut string: PrintCheckOperand<Lhs> + PrintCheckOperand<Rhs>,
{
    let cmp = <Lhs as CmpEqImpl<Rhs>>::cmp_eq_impl(lhs, rhs);
    if cmp { ptr::null_mut() } else { make_check_op_string(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_le_impl<Lhs: Copy, Rhs: Copy>(lhs: Lhs, rhs: Rhs, msg: *const i8) -> *mut string
where
    Lhs: CmpLeImpl<Rhs>,
    *mut string: PrintCheckOperand<Lhs> + PrintCheckOperand<Rhs>,
{
    let cmp = <Lhs as CmpLeImpl<Rhs>>::cmp_le_impl(lhs, rhs);
    if cmp { ptr::null_mut() } else { make_check_op_string(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_lt_impl<Lhs: Copy>(lhs: Lhs, rhs: u32, msg: *const i8) -> *mut string
where
    Lhs: CmpLtImpl<u32>,
    *mut string: PrintCheckOperand<Lhs>,
{
    let cmp = <Lhs as CmpLtImpl<u32>>::cmp_lt_impl(lhs, rhs);
    if cmp { ptr::null_mut() } else { make_check_op_string::<Lhs, u32>(lhs, rhs, msg) }
}

pub trait CmpGtImpl: Sized {
    unsafe fn cmp_gt_impl(lhs: Self, rhs: i32) -> bool;
}

#[inline(always)]
pub unsafe fn check_gt_impl<Lhs: Copy>(lhs: Lhs, rhs: i32, msg: *const i8) -> *mut string
where
    Lhs: CmpGtImpl,
    *mut string: PrintCheckOperand<Lhs>,
{
    let cmp = <Lhs as CmpGtImpl>::cmp_gt_impl(lhs, rhs);
    if cmp { ptr::null_mut() } else { make_check_op_string::<Lhs, i32>(lhs, rhs, msg) }
}

macro_rules! check_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($t:ident, $lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp: bool = {
            rt::local!($t, crate::src::debug::interface_types::Location);
            crate::src::base::logging::cmp_eq_impl_7::<_, *const crate::include::v8_maybe::Maybe<i32>>(&$lhs, &$rhs)
        };
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_usize(
            $lhs,
            crate::src::base::region_allocator::RegionAllocator::ALLOCATION_FAILURE,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_bool(N, $rhs);
        rt::check!(
            _cmp,
            crate::src::base::logging::v8_fatal,
            c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
        );
    };
}
pub(crate) use check_eq;

#[cfg(feature = "v8")]
macro_rules! check_eq_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_10($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr, $count:expr) => {
        $count = $count.wrapping_add(1);
        let _cmp = crate::src::base::logging::cmp_eq_impl_i32($count, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"++count == event_count");
    };
    ($t:ident, $lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp: bool = {
            rt::temp!($t, crate::include::v8_primitive::Utf8Value);
            crate::src::base::logging::cmp_eq_impl_i32($lhs, $rhs)
        };
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_eq_2;

macro_rules! check_eq_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_eq_3;

macro_rules! check_eq_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_bool($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_eq_4;

#[cfg(feature = "v8")]
macro_rules! check_ne {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_tagged($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_usize($lhs, usize::MAX);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_usize(
            crate::src::tasks::cancelable_task::CancelableTaskManager::INVALID_TASK_ID,
            $rhs,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"kInvalidTaskId != id");
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_ne;

#[cfg(feature = "v8")]
macro_rules! check_ne_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_3($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_4(
            crate::include::v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID,
            $rhs,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_ne_2;

#[cfg(feature = "v8")]
macro_rules! check_ne_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ne_impl_node($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_ne_3;

macro_rules! check_ne_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ne_impl_4($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_ne_4;

macro_rules! check_le {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_le_impl_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_le_impl_u32_u32(
            $lhs,
            crate::src::objects::fixed_array::MAX_CAPACITY,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_le_impl_i32_2(crate::src::common::globals::INT32_SIZE, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"kInt32Size <= alignof(ElementType)");
    };
}
pub(crate) use check_le;

macro_rules! check_le_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_le_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_le_2;

#[cfg(feature = "v8")]
macro_rules! check_le_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_le_impl_u32_u32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_le_3;

#[cfg(feature = "v8")]
macro_rules! check_le_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_le_impl_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_le_4;

#[cfg(feature = "v8")]
macro_rules! check_lt {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_lt_impl($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_lt_impl_usize($lhs, crate::src::maglev::maglev_kna_map::MAX_DEPTH);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"depth + 1 < kMaxDepth");
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_lt;

#[cfg(feature = "v8")]
macro_rules! check_lt_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_lt_impl_lhs_u32_u32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_lt_2;

macro_rules! check_lt_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_lt_impl_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_lt_3;

#[cfg(feature = "v8")]
macro_rules! check_lt_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_lt_impl_i32_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_lt_4;

#[cfg(feature = "v8")]
macro_rules! check_ge {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_i32(
            $lhs,
            crate::src::strings::string_search::StringSearchBase::BM_MIN_PATTERN_LENGTH,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"pattern_length >= kBMMinPatternLength");
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_i32(
            $lhs,
            crate::test_::cctest::test_cpu_profiler::COLLECT_SAMPLE_COUNT,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "v8")]
pub(crate) use check_ge;

macro_rules! check_ge_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ge_impl($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_ge_2;

#[cfg(feature = "builtins")]
macro_rules! check_ge_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::builtins::copies::src::base::logging::cmp_ge_impl($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
#[cfg(feature = "builtins")]
pub(crate) use check_ge_3;

macro_rules! check_ge_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_ge_impl_i32_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_ge_4;

macro_rules! check_gt {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_gt_impl($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_gt;

macro_rules! check_gt_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_gt_impl_lhs_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_gt_2;

macro_rules! check_gt_3 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_gt_impl_lhs_usize($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_gt_3;

macro_rules! check_null {
    ($val:expr, $text:literal) => {
        rt::check!($val.is_null(), crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_null;

macro_rules! check_not_null {
    ($val:expr, $text:literal) => {
        rt::check!(!$val.is_null(), crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_not_null;

macro_rules! check_implies {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        rt::check!(!$lhs || $rhs, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_implies;

#[cfg(not(feature = "libv8.so"))]
pub static G_PRINT_STACK_TRACE: rt::Global<Option<unsafe fn()>> = rt::Global::new(None);

#[cfg(not(feature = "libv8.so"))]
pub static G_DCHECK_FUNCTION: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> =
    rt::Global::new(Some(default_dcheck_handler));

#[cfg(not(feature = "libv8.so"))]
pub static G_FATAL_FUNCTION: rt::Global<Option<unsafe fn(*const i8, i32, *const i8)>> = rt::Global::new(None);

pub unsafe fn pretty_print_char(ret: *mut string, ch: i32) {
    rt::object!(oss = ostringstream::construct());
    match ch {
        0 => {
            print_str(oss as *mut ostream, c"'\\0'".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(oss as *mut ostream, c"'\\''".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(oss as *mut ostream, c"'\\\\'".as_ptr());
        }
        7 => {
            print_str(oss as *mut ostream, c"'\\a'".as_ptr());
        }
        8 => {
            print_str(oss as *mut ostream, c"'\\b'".as_ptr());
        }
        12 => {
            print_str(oss as *mut ostream, c"'\\f'".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(oss as *mut ostream, c"'\\n'".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(oss as *mut ostream, c"'\\r'".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(oss as *mut ostream, c"'\\t'".as_ptr());
        }
        11 => {
            print_str(oss as *mut ostream, c"'\\v'".as_ptr());
        }
        _ => {
            if isprint(ch) != 0 {
                print_i8(ostream::shl_i32(print_i8(oss as *mut ostream, 39), ch), 39);
            } else {
                ostream::shl_2(ostream::shl_u32(print_str(ostream::shl_2(oss as *mut ostream, Some(hex)), c"\\x".as_ptr()), ch as u32), Some(dec));
            }
        }
    }
    ostringstream::str(ret, oss);
}

pub unsafe fn default_dcheck_handler(file: *const i8, line: i32, message: *const i8) {
    v8_fatal(c"Debug check failed: %s.".as_ptr(), rt::va!(message))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_print_stack_trace(print_stack_trace: Option<unsafe fn()>) {
    *G_PRINT_STACK_TRACE.p() = print_stack_trace;
}

pub unsafe fn print_stack_trace_if_available() {
    if (*G_PRINT_STACK_TRACE.p()).is_some() {
        rt::known(*G_PRINT_STACK_TRACE.p())();
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_dcheck_function(dcheck_function: Option<unsafe fn(*const i8, i32, *const i8)>) {
    *G_DCHECK_FUNCTION.p() = if dcheck_function.is_some() { dcheck_function } else { Some(default_dcheck_handler) };
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_fatal_function(fatal_function: Option<unsafe fn(*const i8, i32, *const i8)>) {
    *G_FATAL_FUNCTION.p() = fatal_function;
}

pub unsafe fn fatal_oom(type_: OOMType, msg: *const i8) -> ! {
    // Instead of directly aborting here with a message, it could make sense to
    // call a global callback function that would then in turn call (the
    // equivalent of) V8::fatal_process_out_of_memory. This way, calling this
    // function directly would not bypass any OOM handler installed by the
    // embedder. We might still want to keep a function like this though that
    // contains the fallback implementation if no callback has been installed.

    let type_str: *const i8 =
        if matches!(type_, OOMType::Process) { c"process".as_ptr() } else { c"JavaScript".as_ptr() };
    OS::print_error(c"\n\n#\n# Fatal %s out of memory: %s\n#".as_ptr(), rt::va!(type_str, msg));
    print_stack_trace_if_available();
    fflush(*stderr.p());
    if fatal_errors_with_no_security_impact_should_exit() { OS::exit_process(-1) } else { OS::abort() }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn fatal_no_security_impact(format: *const i8, va_: rt::Varargs) -> ! {
    OS::print_error(c"\n\n#\n# Fatal error with no security impact:\n# ".as_ptr(), rt::va!());
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print_error(format, &raw mut arguments as *mut __va_list_tag);
    OS::print_error(c"\n#\n".as_ptr(), rt::va!());
    print_stack_trace_if_available();
    fflush(*stderr.p());
    if fatal_errors_with_no_security_impact_should_exit() { OS::exit_process(-1) } else { OS::abort() }
}

pub unsafe fn print_check_operand_i8(ret: *mut string, cstr: *mut i8) {
    print_check_operand_void(ret, cstr as *mut rt::c_void);
}

pub unsafe fn print_check_operand_i8_i8(ret: *mut string, ch: i8) { pretty_print_char(ret, ch as i32); }

pub unsafe fn print_check_operand_str(ret: *mut string, cstr: *const i8) {
    print_check_operand(ret, cstr as *const rt::c_void);
}

pub unsafe fn print_check_operand_str_2(ret: *mut string, cstr: *const i8) {
    print_check_operand(ret, cstr as *const rt::c_void);
}

pub unsafe fn print_check_operand_i8_2(ret: *mut string, cstr: *mut i8) {
    print_check_operand_void(ret, cstr as *mut rt::c_void);
}

pub unsafe fn print_check_operand_i8_i8_2(ret: *mut string, ch: i8) { pretty_print_char(ret, ch as i32); }

rt::forward!(*mut string as PrintCheckOperand<i8>: print_check_operand(ret: Self, ch: i8) = print_check_operand_i8_i8_2);

pub unsafe fn print_check_operand_str_3(ret: *mut string, cstr: *const u8) {
    print_check_operand(ret, cstr as *const rt::c_void);
}

pub unsafe fn print_check_operand_u8(ret: *mut string, cstr: *mut u8) {
    print_check_operand_void(ret, cstr as *mut rt::c_void);
}

pub unsafe fn print_check_operand_u8_u8(ret: *mut string, ch: u8) { pretty_print_char(ret, ch as i32); }

rt::forward!(*mut string as PrintCheckOperand<u8>: print_check_operand(ret: Self, ch: u8) = print_check_operand_u8_u8);

/// FailureMessage is a stack allocated object which has a special marker field
/// at the start and at the end. This makes it possible to retrieve the embedded
/// message from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureMessage {
    pub start_marker: usize,
    pub message: [i8; FailureMessage::MESSAGE_BUFFER_SIZE as usize],
    pub end_marker: usize,
}

impl FailureMessage {
    #[inline]
    pub unsafe fn construct(this: *mut Self, format: *const i8, arguments: *mut __va_list_tag) {
        (*this).start_marker = Self::START_MARKER;
        (*this).end_marker = Self::END_MARKER;
        rt::memset_inline(&raw mut (*this).message as *mut rt::c_void, 0i32, arraysize!((*this).message));
        OS::vsnprintf(&raw mut (*this).message[0], arraysize!((*this).message), format, arguments);
    }

    pub const START_MARKER: usize = 0xdecade10;

    pub const END_MARKER: usize = 0xdecade11;

    pub const MESSAGE_BUFFER_SIZE: i32 = 512;
}

#[cfg(not(feature = "libv8.so"))]
#[inline(never)]
pub unsafe fn v8_fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    // Format the error message into a stack object for later retrieveal by the
    // crash processor.
    rt::local!(message = FailureMessage::construct(format, &raw mut arguments as *mut __va_list_tag));
    if (*G_FATAL_FUNCTION.p()).is_some() {
        rt::known(*G_FATAL_FUNCTION.p())(file, line, &raw mut (*message).message as *const i8);
    }
    fflush(*stdout.p());
    fflush(*stderr.p());
    // Print the formatted message to stdout without cropping the output.
    if controlled_crashes_are_harmless() {
        OS::print_error(c"\n\n#\n# Safely terminating process\n# ".as_ptr(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::print_error(c"The following harmless error was encountered: ".as_ptr(), rt::va!());
    } else {
        OS::print_error(c"\n\n#\n# Fatal error\n# ".as_ptr(), rt::va!());
    }
    // Print the error message.
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print_error(format, &raw mut arguments as *mut __va_list_tag);
    // Print the message object's address to force stack allocation.
    OS::print_error(c"\n#\n#\n#\n#FailureMessage Object: %p".as_ptr(), rt::va!(message));
    print_stack_trace_if_available();
    fflush(*stderr.p());
    OS::abort()
}

#[inline(never)]
pub unsafe fn v8_dcheck(message: *const i8) {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    if dcheck_failures_are_ignored() {
        OS::print_error(c"# Ignoring debug check failure: %s\n".as_ptr(), rt::va!(message));
        return;
    }
    rt::known(*G_DCHECK_FUNCTION.p())(file, line, message);
}

macro_rules! check_5 {
    ($condition:expr, $text:literal) => {
        if !$condition {
            crate::src::base::logging::v8_fatal(c"Check failed: %s.".as_ptr(), rt::va!($text.as_ptr()));
        }
    };
}
pub(crate) use check_5;

macro_rules! dcheck {
    ($condition:expr, $text:literal) => {};
}
pub(crate) use dcheck;

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/logging.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

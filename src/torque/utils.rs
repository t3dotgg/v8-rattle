// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.cc, src/torque/utils.h

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command;
use crate::lib::string;
use crate::lib::algorithm::{find, replace, transform_i8_fn};
use crate::lib::ctype::{isdigit, islower, isupper, isxdigit, tolower, toupper};
use crate::lib::fstream::{basic_ifstream, basic_ofstream};
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_node, __hash_node_destructor, __hash_table, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{BasicIosVtable, basic_ios, fpos, ios_base, ios_base_seekdir};
use crate::lib::iterator::{
    ReverseIteratorString_2, __wrap_iter, back_inserter, begin_const, distance_4, end_const, eq_wrap_iter,
    eq_wrap_iter_wrap_iter, istreambuf_iterator, ne_ptr___wrap_iter,
};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{Construct_3, allocator, allocator_traits, unique_ptr_2};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional};
use crate::lib::ostream::{BasicOstreamVtable, basic_ostream, print_i8, print_str, print_string, print_u8};
use crate::lib::queue::QueueBlock;
use crate::lib::set::SetType;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, add_move_str, add_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorType, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_set::{UnorderedSetBlock, unordered_set};
use crate::lib::utility::{PairStringBasicStringConstStringBasicStringConst, __exception_guard_exceptions};
use crate::lib::vector::{
    VectorBlockPtrAllocator_2, VectorConstructTransaction, VectorDefinitionLocation, VectorGenericParameter,
    VectorStringAllocator, VectorStringPairAllocatorString, VectorTorqueMessage, VectorTypePtrAllocator,
    VectorTypePtrOptionalAllocator, vector, vector_destroy_vector,
};
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::hashing::hash;
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::{Use, use_};
use crate::src::codegen::signature::Eq;
use crate::src::compiler::common_operator::HashValue;
use crate::src::torque::{declarable, types};
use crate::src::torque::ast::{GenericParameter, Identifier, print_identifier};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::{any_of, transform_type_ptr_ptr_wrap_iter};
use crate::src::torque::copies::lib::ostream::{BASIC_OSTREAM_TYPE_INFO, print_string_view};
use crate::src::torque::copies::lib::streambuf::BASIC_STREAMBUF_TYPE_INFO;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES;
use crate::src::torque::declarable::{
    Call, Callable, CurrentScope, Declarable, Macro, PrintGenericCallableClosure, QualifiedName, Scope,
    SpecializationRequester, print_qualified_name,
};
use crate::src::torque::instructions::{
    DefinitionLocation, PrintCallCsaMacroAndBranchInstructionClosure, PrintCallIntrinsicInstructionClosure,
};
use crate::src::torque::rust_generator::{EmitBlockWithDeclarationsClosure, WriteFunctionHeadClosure};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, print_source_position};
use crate::src::torque::types::{
    AbstractType, AggregateType, BuiltinPointerType, ClassType, ExtendClosure, Type, print_type_ptr,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessage {
    pub message: basic_string<i8>,
    pub position: optional<SourcePosition>,
    pub kind: TorqueMessageKind,
}

impl TorqueMessage {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).message);
        (*this).position = optional::<SourcePosition>::new();
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl ConstructCopy<*const TorqueMessage, 0, (), (), (), (), (), (), (), (), (), (), 0> for TorqueMessage {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TorqueMessage::construct_copy(this, p1) }
}

impl ConstructCopy<*mut TorqueMessage, 0, (), (), (), (), (), (), (), (), (), (), 0> for TorqueMessage {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { TorqueMessage::construct_move(this, p1) }
}

impl modules_fuzztest::AssignMove<*const TorqueMessage, (), ()> for TorqueMessage {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { TorqueMessage::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TorqueMessage::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TorqueMessageKind {
    Error,
    Lint,
}

impl rt::Destroy for TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMessage) { TorqueMessage::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessages {
    pub _empty: u8,
}

pub unsafe fn to_string_i8<const N: usize>(ret: *mut basic_string<i8>, args: *const [i8; N]) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(Use::new::<basic_ostream>(print_str(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        args as *const i8
    )));
    basic_stringstream::str(ret, stream);
}

pub trait ToString_12<T, Args0>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: T);
}

pub unsafe fn to_string_string<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString<T, Args1, Args2, U, Args0, Args3>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: T, args_2: Args1, args_3: Args2, args_4: U);
}

pub unsafe fn to_string_type_type_type<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
    args_4: *const Type,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_13<const N: usize, Args1, const M: usize, Args0, Args2>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: Args1, args_3: Args2, args_4: *const Type);
}

pub trait ToString_3<Args0, Args1, T, U, Args4, V, Args2, Args3, Args5>: Sized {
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: U,
        args_5: Args4,
        args_6: V,
    );
}

pub unsafe fn to_string_string_usize(
    ret: *mut basic_string<i8>,
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type<const N: usize>(ret: *mut basic_string<i8>, args: *const [i8; N], args_2: *const Type) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(rt::ok!(types::print_type(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2
        )))
    );
    basic_stringstream::str(ret, stream);
}

pub trait ToString_6<T, U, Args0, Args1>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: Args1);
}

pub unsafe fn to_string_4<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(print_string(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub trait ToString_7<const N: usize, T, Args0, Args1>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: T);
}

pub unsafe fn to_string_string_ref_usize(
    ret: *mut basic_string<i8>,
    args: *const [i8; 11],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 2],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 13] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_i32(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_10,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_11 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_i32(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_12,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_13 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_9<const N: usize, Args1, const M: usize, T, const K: usize, U, Args0, Args2, Args3, Args4, Args5>:
    Sized
{
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: T,
        args_5: Args4,
        args_6: U,
    );
}

pub unsafe fn to_string_type_type_isize(
    ret: *mut basic_string<i8>,
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_isize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6
            ))),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_string_i8<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_5<const N: usize, T, Args2, Args0, Args1>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: T, args_3: Args2);
}

pub unsafe fn to_string_i8_array_string_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 12],
    args_2: *mut basic_string<i8>,
    args_3: *mut *const i8,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_3,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_str<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_qualified_name<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const QualifiedName,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_qualified_name(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_10<
    const N: usize,
    const M: usize,
    T,
    const K: usize,
    const L: usize,
    U,
    const N2: usize,
    Args0,
    Args2,
    Args3,
    Args4,
    Args6,
    Args7,
    Args8,
>: Sized
{
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: *const basic_string<i8>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: *mut usize,
        args_7: Args6,
        args_8: U,
        args_9: Args8,
    );
}

pub unsafe fn to_string_str_usize(
    ret: *mut basic_string<i8>,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_2<const N: usize, T, const M: usize, U, const K: usize, Args0, Args1, Args2, Args3, Args4>:
    Sized
{
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: T, args_3: Args2, args_4: U, args_5: Args4);
}

pub unsafe fn to_string_i32(
    ret: *mut basic_string<i8>,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_i32(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_i8_string<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_15<
    const N: usize,
    const M: usize,
    T,
    const K: usize,
    U,
    const L: usize,
    V,
    W,
    Args0,
    Args2,
    Args3,
    Args4,
    Args5,
    Args6,
    Args7,
    Args8,
    Args9,
>: Sized
{
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: *const basic_string<i8>,
        args_3: Args2,
        args_4: T,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args5,
        args_9: Args8,
        args_10: W,
    );
}

pub unsafe fn to_string_string_string_ref_string_basic_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 48],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 21],
    args_8: *mut basic_string<i8>,
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_10 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_usize_ref_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const basic_string<i8>,
    args_9: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_string<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_str_i8(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_qualified_name(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_qualified_name(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_8<const N: usize, Args1, const M: usize, T, Args0, Args2, Args3>: Sized {
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: *const [i8; 2],
    );
}

pub unsafe fn to_string_type_i8_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 15],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_type_2<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_14<const N: usize, T, const M: usize, Args0, Args1, Args2>: Sized {
    unsafe fn to_string(ret: *mut basic_string<i8>, args: Args0, args_2: Args1, args_3: Args2);
}

pub unsafe fn to_string_string_ref_string<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_4<
    const N: usize,
    Args1,
    const M: usize,
    T,
    const K: usize,
    U,
    const L: usize,
    Args0,
    Args2,
    Args3,
    Args4,
    Args5,
    Args6,
>: Sized
{
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: *mut T,
        args_5: Args4,
        args_6: U,
        args_7: Args6,
    );
}

pub unsafe fn to_string_string_basic_string_string_basic_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 17],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 7],
    args_6: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_2<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_identifier<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; M],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_identifier(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_2(
    ret: *mut basic_string<i8>,
    args: *const [i8; 18],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_i8(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_void(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_5 as *const rt::c_void,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_5<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(print_string(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_i8_str(
    ret: *mut basic_string<i8>,
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 43],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_ref_i8(
    ret: *mut basic_string<i8>,
    args: *const [i8; 22],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_3<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut usize,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_source_position_2(
    ret: *mut basic_string<i8>,
    args: *const [i8; 24],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_source_position(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_6<const N: usize, T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const T,
) where
    *mut basic_ostream: declarable::PrintType<U>,
{
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(rt::ok!(<*mut basic_ostream as declarable::PrintType<U>>::print_type(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2 as *const U
        )))
    );
    basic_stringstream::str(ret, stream);
}

pub trait ToString_11<Args0, Args1, T, Args3, U, Args5, V, Args7, Args2, Args4, Args6>: Sized {
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    );
}

pub unsafe fn to_string_string_string_string_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 25],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 11],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 27],
    args_8: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_string_ref_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 26],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_ptr_vector_source_position(
    ret: *mut basic_string<i8>,
    args: *const [i8; 27],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const VectorTypePtrAllocator,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(print_type_ptr(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_source_position(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_i32(
    ret: *mut basic_string<i8>,
    args: *const [i8; 32],
    args_2: *mut i32,
    args_3: *const [i8; 5],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_i32(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_ptr_vector_i8(
    ret: *mut basic_string<i8>,
    args: *const [i8; 36],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const VectorTypePtrAllocator,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(print_type_ptr(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_i8_type(
    ret: *mut basic_string<i8>,
    args: *const [i8; 36],
    args_2: *const Type,
    args_3: *const [i8; 29],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_aggregate_type(
    ret: *mut basic_string<i8>,
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const Type
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_builtin_pointer_type(
    ret: *mut basic_string<i8>,
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const Type
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_basic_string_string_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 42],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 33],
    args_4: *mut basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_identifier(
    ret: *mut basic_string<i8>,
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_identifier(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_basic_string_i8(
    ret: *mut basic_string<i8>,
    args: *const [i8; 44],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub trait ToString_16<
    const N: usize,
    Args1,
    const M: usize,
    const K: usize,
    T,
    const L: usize,
    Args0,
    Args2,
    Args4,
    Args5,
    Args6,
>: Sized
{
    unsafe fn to_string(
        ret: *mut basic_string<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: *const Type,
        args_5: Args4,
        args_6: *mut T,
        args_7: Args6,
    );
}

pub unsafe fn to_string_type_usize(
    ret: *mut basic_string<i8>,
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_identifier(ret: *mut basic_string<i8>, args: *const [i8; 46], args_2: *mut *mut Identifier) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(print_identifier(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            *args_2
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_string_string<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
    args_6: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_i8_identifier(
    ret: *mut basic_string<i8>,
    args: *const [i8; 59],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 11],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_identifier(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_ptr_vector_list_print_adaptor(
    ret: *mut basic_string<i8>,
    args: *const [i8; 64],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut ListPrintAdaptorTypePrintListClosure,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(print_type_3(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6
            ))),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_7<const N: usize>(ret: *mut basic_string<i8>, args: *const [i8; N], args_2: *mut usize) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const i8
        )),
        Use::new::<basic_ostream>(basic_ostream::shl_usize(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            *args_2
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_ref_string_basic_string<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_i8_string_ref<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_ref<const N: usize, const M: usize, const K: usize, const L: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
    args_7: *const [i8; L],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_usize_ref_string_basic_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 10],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 10],
    args_8: *mut basic_string<i8>,
    args_9: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_residue_class(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 12],
    args_4: *mut ResidueClass,
    args_5: *const [i8; 9],
    args_6: *mut usize,
    args_7: *const [i8; 15],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_residue_class(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_3<const N: usize, const M: usize, const K: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; N],
    args_4: *mut usize,
    args_5: *const [i8; M],
    args_6: *mut usize,
    args_7: *const [i8; K],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_ref_string_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 17],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 19],
    args_8: *const basic_string<i8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_str_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *mut *const i8,
    args_5: *const [i8; 9],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_view_string_view(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string_view<i8, CharTraitsI8>,
    args_5: *const [i8; 10],
    args_6: *mut basic_string_view<i8, CharTraitsI8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string_view(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string_view(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_str_str(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 10],
    args_6: *mut *const i8,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_string_view_type(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut basic_string_view<i8, CharTraitsI8>,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut basic_string_view<i8, CharTraitsI8>,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string_view(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string_view(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_bool(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 43],
    args_4: *mut bool,
    args_5: *const [i8; 15],
    args_6: *const bool,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_bool(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_bool(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_ptr_vector_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 57],
    args_4: *mut VectorTypePtrAllocator,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(print_type_ptr(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_string(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 65],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut usize,
    args_7: *const [i8; 13],
    args_8: *mut usize,
    args_9: *const [i8; 5],
    args_10: *mut usize,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_9 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_10,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize_ref_i8(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 33],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(basic_ostream::shl_usize(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_4,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_type_identifier(
    ret: *mut basic_string<i8>,
    args: *const [i8; 9],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 60],
    args_4: *const Type,
    args_5: *const [i8; 15],
    args_6: *mut *mut Identifier,
    args_7: *const [i8; 176],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3 as *const i8,
            )),
            Use::new::<basic_ostream>(rt::ok!(types::print_type(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4
            ))),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5 as *const i8,
            )),
            Use::new::<basic_ostream>(print_identifier(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_6,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_str(
    ret: *mut basic_string<i8>,
    args: *mut *const i8,
    args_2: *const [i8; 37],
    args_3: *mut *const i8,
    args_4: *const [i8; 12],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const i8,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *args_3,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_string_string(
    ret: *mut basic_string<i8>,
    args: *const basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 20],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 21],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_usize(ret: *mut basic_string<i8>, args: *const usize) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(Use::new::<basic_ostream>(basic_ostream::shl_usize(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        *args
    )));
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_class_type(
    ret: *mut basic_string<i8>,
    args: *const ClassType,
    args_2: *const [i8; 54],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(rt::ok!(types::print_type(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args as *const Type
        ))),
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2 as *const i8
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_type(ret: *mut basic_string<i8>, args: *const Type, args_2: *const [i8; 55]) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<basic_ostream>(rt::ok!(types::print_type(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args
        ))),
        Use::new::<basic_ostream>(print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            args_2 as *const i8
        ))
    );
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_string_string_ref(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 17],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_string_string_ref_2(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 45],
    args_7: *const basic_string<i8>,
    args_8: *const [i8; 2],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_5,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_6 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_7,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_8 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_2(ret: *mut basic_string<i8>, args: *mut basic_string<i8>) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(Use::new::<basic_ostream>(print_string(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        args
    )));
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_i8_array_string_move<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 2],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; N],
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_2 as *const i8,
            )),
            Use::new::<basic_ostream>(print_string(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_3,
            )),
            Use::new::<basic_ostream>(print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                args_4 as *const i8,
            )),
        ];
    }
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string(ret: *mut basic_string<i8>, args: *mut usize) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(Use::new::<basic_ostream>(basic_ostream::shl_usize(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        *args
    )));
    basic_stringstream::str(ret, stream);
}

pub unsafe fn to_string_source_position(ret: *mut basic_string<i8>, args: *mut SourcePosition) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    use_!(Use::new::<basic_ostream>(print_source_position(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        *args
    )));
    basic_stringstream::str(ret, stream);
}

impl<const N: usize> ToString_12<*const [i8; N], *const [i8; N]> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N]) { to_string_i8::<N>(ret, args) }
}

impl<const N: usize, const M: usize, T: Copy>
    ToString<*const [i8; N], *const basic_string<i8>, *const [i8; M], *mut basic_string<i8>, *const [i8; N], T>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
        args_4: Self,
    ) {
        to_string_string::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl<const N: usize, const M: usize> ToString_13<N, *const Type, M, *const [i8; N], *const [i8; M]>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const Type,
        args_3: *const [i8; M],
        args_4: *const Type,
    ) {
        to_string_type_type_type::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_3<
        *const [i8; 10],
        *mut usize,
        [i8; 19],
        *const basic_string<i8>,
        *const [i8; 8],
        *mut usize,
        *const [i8; 19],
        *const basic_string<i8>,
        usize,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 10],
        args_2: *mut usize,
        args_3: *const [i8; 19],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 8],
        args_6: *mut usize,
    ) {
        to_string_string_usize(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize> ToString_6<[i8; N], Type, *const [i8; N], *const Type> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *const Type) { to_string_type::<N>(ret, args, args_2) }
}

impl<const N: usize, T: Copy> ToString_7<N, *mut basic_string<i8>, *const [i8; N], T> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: Self) { to_string_4::<N>(ret, args, args_2) }
}

impl
    ToString_9<
        11,
        *mut isize,
        17,
        *const Type,
        17,
        *const Type,
        *const [i8; 11],
        *const [i8; 17],
        *const Type,
        *const [i8; 17],
        *const Type,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 11],
        args_2: *mut isize,
        args_3: *const [i8; 17],
        args_4: *const Type,
        args_5: *const [i8; 17],
        args_6: *const Type,
    ) {
        to_string_type_type_isize(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize>
    ToString_5<N, *const basic_string<i8>, *const [i8; M], *const [i8; N], *const basic_string<i8>>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *const basic_string<i8>, args_3: *const [i8; M]) {
        to_string_i8_array_string_i8::<N, M>(ret, args, args_2, args_3)
    }
}

impl ToString_5<12, *mut basic_string<i8>, *mut *const i8, *const [i8; 12], *mut basic_string<i8>>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 12], args_2: Self, args_3: *mut *const i8) {
        to_string_i8_array_string_ref(ret, args, args_2, args_3)
    }
}

impl<const N: usize, const M: usize>
    ToString<
        *const [i8; N],
        *mut *const i8,
        *const [i8; M],
        *const basic_string<i8>,
        *const [i8; N],
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *mut *const i8,
        args_3: *const [i8; M],
        args_4: *const basic_string<i8>,
    ) {
        to_string_string_str::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl<const N: usize, const M: usize>
    ToString<*const [i8; N], *mut *const i8, *const [i8; M], *const QualifiedName, *const [i8; N], *const QualifiedName>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *mut *const i8,
        args_3: *const [i8; M],
        args_4: *const QualifiedName,
    ) {
        to_string_qualified_name::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_10<
        13,
        21,
        *const i8,
        2,
        22,
        *const usize,
        58,
        *const [i8; 13],
        *const [i8; 21],
        *const *const i8,
        *const [i8; 2],
        *const [i8; 22],
        *const usize,
        *const [i8; 58],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 13],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 21],
        args_4: *const *const i8,
        args_5: *const [i8; 2],
        args_6: *mut usize,
        args_7: *const [i8; 22],
        args_8: *const usize,
        args_9: *const [i8; 58],
    ) {
        to_string_str_usize(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl
    ToString_2<
        13,
        *const basic_string<i8>,
        40,
        *const i32,
        2,
        *const [i8; 13],
        *const basic_string<i8>,
        *const [i8; 40],
        *const i32,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 13],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 40],
        args_4: *const i32,
        args_5: *const [i8; 2],
    ) {
        to_string_i32(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize, const M: usize, const K: usize>
    ToString_2<
        N,
        *const basic_string<i8>,
        M,
        *const basic_string<i8>,
        K,
        *const [i8; N],
        *const basic_string<i8>,
        *const [i8; M],
        *const basic_string<i8>,
        *const [i8; K],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; K],
    ) {
        to_string_string_i8_string::<N, M, K>(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_15<
        14,
        14,
        *const basic_string<i8>,
        48,
        basic_string<i8>,
        21,
        basic_string<i8>,
        *const [i8; 2],
        *const [i8; 14],
        *const [i8; 14],
        *const basic_string<i8>,
        *const [i8; 48],
        *mut basic_string<i8>,
        *const [i8; 21],
        basic_string<i8>,
        *const basic_string<i8>,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 14],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 14],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 48],
        args_6: Self,
        args_7: *const [i8; 21],
        args_8: Self,
        args_9: *const basic_string<i8>,
        args_10: *const [i8; 2],
    ) {
        to_string_string_string_ref_string_basic_string(
            ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl
    ToString_10<
        14,
        14,
        basic_string<i8>,
        6,
        26,
        *const basic_string<i8>,
        2,
        *const [i8; 14],
        *const [i8; 14],
        *const basic_string<i8>,
        *const [i8; 6],
        *const [i8; 26],
        *const basic_string<i8>,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 14],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 14],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 6],
        args_6: *mut usize,
        args_7: *const [i8; 26],
        args_8: *const basic_string<i8>,
        args_9: *const [i8; 2],
    ) {
        to_string_string_usize_ref_string(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl<const N: usize, const M: usize>
    ToString<
        *const [i8; N],
        *const basic_string<i8>,
        *const [i8; M],
        *const basic_string<i8>,
        *const [i8; N],
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
        args_4: *const basic_string<i8>,
    ) {
        to_string_string_string::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_2<
        14,
        *const basic_string<i8>,
        3,
        *mut *const i8,
        33,
        *const [i8; 14],
        *const basic_string<i8>,
        *const [i8; 3],
        *const i8,
        *const [i8; 33],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 14],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 3],
        args_4: *mut *const i8,
        args_5: *const [i8; 33],
    ) {
        to_string_str_i8(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl ToString_5<14, *const QualifiedName, *const [i8; 2], *const [i8; 14], *const QualifiedName>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 14], args_2: *const QualifiedName, args_3: *const [i8; 2]) {
        to_string_i8_array_qualified_name(ret, args, args_2, args_3)
    }
}

impl ToString_8<15, *mut basic_string<i8>, 27, Type, *const [i8; 15], *const [i8; 27], *const Type>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 15],
        args_2: Self,
        args_3: *const [i8; 27],
        args_4: *const Type,
        args_5: *const [i8; 2],
    ) {
        to_string_type_i8_string(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize, const M: usize> ToString_14<N, Type, M, *const [i8; N], *const Type, *const [i8; M]>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *const Type, args_3: *const [i8; M]) {
        to_string_i8_array_type_2::<N, M>(ret, args, args_2, args_3)
    }
}

impl<const N: usize>
    ToString_4<
        N,
        *const basic_string<i8>,
        14,
        basic_string<i8>,
        27,
        *mut basic_string<i8>,
        2,
        *const [i8; N],
        *const [i8; 14],
        *mut basic_string<i8>,
        *const [i8; 27],
        *mut basic_string<i8>,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 14],
        args_4: Self,
        args_5: *const [i8; 27],
        args_6: Self,
        args_7: *const [i8; 2],
    ) {
        to_string_string_ref_string::<N>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_3<
        *const [i8; 17],
        *const basic_string<i8>,
        [i8; 15],
        *mut basic_string<i8>,
        *const [i8; 7],
        *mut basic_string<i8>,
        *const [i8; 15],
        basic_string<i8>,
        basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 17],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 15],
        args_4: Self,
        args_5: *const [i8; 7],
        args_6: Self,
    ) {
        to_string_string_basic_string_string_basic_string(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToString_3<
        *const [i8; N],
        *const basic_string<i8>,
        [i8; M],
        *mut usize,
        *const [i8; K],
        *mut usize,
        *const [i8; M],
        T,
        usize,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
        args_4: *mut usize,
        args_5: *const [i8; K],
        args_6: *mut usize,
    ) {
        to_string_usize_2::<N, M, K>(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize>
    ToString_5<N, *mut *mut Identifier, *const [i8; M], *const [i8; N], *mut *mut Identifier>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *mut *mut Identifier, args_3: *const [i8; M]) {
        to_string_i8_array_identifier::<N, M>(ret, args, args_2, args_3)
    }
}

impl
    ToString_3<
        *const [i8; 18],
        *const basic_string<i8>,
        [i8; 8],
        *const i8,
        *mut *mut Scope,
        *const [i8; 2],
        *const [i8; 8],
        *const i8,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 18],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 8],
        args_4: *const i8,
        args_5: *mut *mut Scope,
        args_6: *const [i8; 2],
    ) {
        to_string_i8_2(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, T: Copy> ToString_7<N, *const basic_string<i8>, *const [i8; N], T> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *const basic_string<i8>) {
        to_string_5::<N>(ret, args, args_2)
    }
}

impl
    ToString_2<
        22,
        *mut *const i8,
        3,
        *const basic_string<i8>,
        43,
        *const [i8; 22],
        *mut *const i8,
        *const [i8; 3],
        *const basic_string<i8>,
        *const [i8; 43],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 22],
        args_2: *mut *const i8,
        args_3: *const [i8; 3],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 43],
    ) {
        to_string_string_i8_str(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_2<
        22,
        *const basic_string<i8>,
        15,
        *mut basic_string<i8>,
        2,
        *const [i8; 22],
        *const basic_string<i8>,
        *const [i8; 15],
        *mut basic_string<i8>,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 22],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 15],
        args_4: Self,
        args_5: *const [i8; 2],
    ) {
        to_string_string_ref_i8(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToString_2<N, *mut usize, M, *mut usize, K, *const [i8; N], T, *const [i8; M], usize, *const [i8; K]>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *mut usize,
        args_3: *const [i8; M],
        args_4: *mut usize,
        args_5: *const [i8; K],
    ) {
        to_string_usize_3::<N, M, K>(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString<
        *const [i8; 24],
        *const basic_string<i8>,
        *const [i8; 58],
        *mut SourcePosition,
        *const [i8; 24],
        SourcePosition,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 24],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 58],
        args_4: *mut SourcePosition,
    ) {
        to_string_source_position_2(ret, args, args_2, args_3, args_4)
    }
}

impl ToString_6<[i8; 25], Macro, *const [i8; 25], *const Macro> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 25], args_2: *const Macro) {
        to_string_6::<25, Macro, Callable>(ret, args, args_2)
    }
}

impl ToString_6<[i8; 49], AbstractType, *const [i8; 49], *const AbstractType> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 49], args_2: *const AbstractType) {
        to_string_6::<49, AbstractType, Type>(ret, args, args_2)
    }
}

impl
    ToString_11<
        *const [i8; 25],
        *mut basic_string<i8>,
        [i8; 6],
        *const basic_string<i8>,
        [i8; 11],
        *const basic_string<i8>,
        [i8; 27],
        *mut basic_string<i8>,
        *const [i8; 6],
        *const [i8; 11],
        *const [i8; 27],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 25],
        args_2: Self,
        args_3: *const [i8; 6],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 11],
        args_6: *const basic_string<i8>,
        args_7: *const [i8; 27],
        args_8: Self,
    ) {
        to_string_string_string_string_ref(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl
    ToString_3<
        *const [i8; 26],
        *const basic_string<i8>,
        [i8; 6],
        *const basic_string<i8>,
        *const [i8; 27],
        *mut basic_string<i8>,
        *const [i8; 6],
        *const basic_string<i8>,
        *mut basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 26],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 6],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 27],
        args_6: Self,
    ) {
        to_string_string_string_ref_string(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize, T: Copy> ToString_5<N, *mut basic_string<i8>, *const [i8; M], *const [i8; N], T>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: Self, args_3: *const [i8; M]) {
        to_string_i8_array::<N, M>(ret, args, args_2, args_3)
    }
}

impl
    ToString_9<
        27,
        *const basic_string<i8>,
        14,
        *const VectorTypePtrAllocator,
        15,
        *mut SourcePosition,
        *const [i8; 27],
        *const [i8; 14],
        *const VectorTypePtrAllocator,
        *const [i8; 15],
        SourcePosition,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 27],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 14],
        args_4: *const VectorTypePtrAllocator,
        args_5: *const [i8; 15],
        args_6: *mut SourcePosition,
    ) {
        to_string_type_ptr_vector_source_position(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ToString<
        *const [i8; 32],
        *mut i32,
        *const [i8; 5],
        *const basic_string<i8>,
        *const [i8; 32],
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 32],
        args_2: *mut i32,
        args_3: *const [i8; 5],
        args_4: *const basic_string<i8>,
    ) {
        to_string_string_i32(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_8<
        36,
        *const basic_string<i8>,
        14,
        VectorTypePtrAllocator,
        *const [i8; 36],
        *const [i8; 14],
        *const VectorTypePtrAllocator,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 36],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 14],
        args_4: *const VectorTypePtrAllocator,
        args_5: *const [i8; 2],
    ) {
        to_string_type_ptr_vector_i8(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl ToString_8<36, *const Type, 29, Type, *const [i8; 36], *const [i8; 29], *const Type> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 36],
        args_2: *const Type,
        args_3: *const [i8; 29],
        args_4: *const Type,
        args_5: *const [i8; 2],
    ) {
        to_string_type_i8_type(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl ToString_13<37, *mut AggregateType, 20, *const [i8; 37], *const [i8; 20]> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 37],
        args_2: *mut AggregateType,
        args_3: *const [i8; 20],
        args_4: *const Type,
    ) {
        to_string_type_aggregate_type(ret, args, args_2, args_3, args_4)
    }
}

impl ToString_14<39, BuiltinPointerType, 2, *const [i8; 39], *const BuiltinPointerType, *const [i8; 2]>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 39], args_2: *const BuiltinPointerType, args_3: *const [i8; 2]) {
        to_string_i8_array_builtin_pointer_type(ret, args, args_2, args_3)
    }
}

impl
    ToString<
        *const [i8; 42],
        *mut basic_string<i8>,
        *const [i8; 33],
        *mut basic_string<i8>,
        *const [i8; 42],
        basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 42], args_2: Self, args_3: *const [i8; 33], args_4: Self) {
        to_string_string_basic_string_string_ref(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString<
        *const [i8; 43],
        *mut *mut Identifier,
        *const [i8; 18],
        *const basic_string<i8>,
        *const [i8; 43],
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 43],
        args_2: *mut *mut Identifier,
        args_3: *const [i8; 18],
        args_4: *const basic_string<i8>,
    ) {
        to_string_string_identifier(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_2<
        44,
        *mut basic_string<i8>,
        22,
        *mut basic_string<i8>,
        3,
        *const [i8; 44],
        *mut basic_string<i8>,
        *const [i8; 22],
        basic_string<i8>,
        *const [i8; 3],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 44],
        args_2: Self,
        args_3: *const [i8; 22],
        args_4: Self,
        args_5: *const [i8; 3],
    ) {
        to_string_string_basic_string_i8(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_16<
        45,
        *const Type,
        21,
        16,
        usize,
        2,
        *const [i8; 45],
        *const [i8; 21],
        *const [i8; 16],
        usize,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 45],
        args_2: *const Type,
        args_3: *const [i8; 21],
        args_4: *const Type,
        args_5: *const [i8; 16],
        args_6: *mut usize,
        args_7: *const [i8; 2],
    ) {
        to_string_type_usize(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ToString_7<46, *mut *mut Identifier, *const [i8; 46], *mut *mut Identifier> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; 46], args_2: *mut *mut Identifier) {
        to_string_identifier(ret, args, args_2)
    }
}

impl<const N: usize, const M: usize, const K: usize>
    ToString_3<
        *const [i8; N],
        *const basic_string<i8>,
        [i8; M],
        *const basic_string<i8>,
        *const [i8; K],
        *const basic_string<i8>,
        *const [i8; M],
        *const basic_string<i8>,
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; K],
        args_6: *const basic_string<i8>,
    ) {
        to_string_string_string_string::<N, M, K>(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ToString_8<59, *mut *mut Identifier, 11, Type, *const [i8; 59], *const [i8; 11], *const Type>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 59],
        args_2: *mut *mut Identifier,
        args_3: *const [i8; 11],
        args_4: *const Type,
        args_5: *const [i8; 2],
    ) {
        to_string_type_i8_identifier(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_9<
        64,
        *const basic_string<i8>,
        15,
        *mut ListPrintAdaptorTypePrintListClosure,
        17,
        *const Type,
        *const [i8; 64],
        *const [i8; 15],
        ListPrintAdaptorTypePrintListClosure,
        *const [i8; 17],
        *const Type,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 64],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 15],
        args_4: *mut ListPrintAdaptorTypePrintListClosure,
        args_5: *const [i8; 17],
        args_6: *const Type,
    ) {
        to_string_type_ptr_vector_list_print_adaptor(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, T: Copy> ToString_7<N, *mut usize, *const [i8; N], T> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const [i8; N], args_2: *mut usize) { to_string_7::<N>(ret, args, args_2) }
}

impl<const N: usize>
    ToString_4<
        N,
        *mut basic_string<i8>,
        13,
        usize,
        10,
        *mut basic_string<i8>,
        11,
        *const [i8; N],
        *const [i8; 13],
        *mut usize,
        *const [i8; 10],
        basic_string<i8>,
        *const [i8; 11],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: Self,
        args_3: *const [i8; 13],
        args_4: *mut usize,
        args_5: *const [i8; 10],
        args_6: Self,
        args_7: *const [i8; 11],
    ) {
        to_string_usize_ref_string_basic_string::<N>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<const N: usize, const M: usize, const K: usize>
    ToString_2<
        N,
        *mut basic_string<i8>,
        M,
        *const basic_string<i8>,
        K,
        *const [i8; N],
        *mut basic_string<i8>,
        *const [i8; M],
        *const basic_string<i8>,
        *const [i8; K],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: Self,
        args_3: *const [i8; M],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; K],
    ) {
        to_string_string_i8_string_ref::<N, M, K>(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize, const M: usize, const K: usize, const L: usize, T: Copy>
    ToString_4<
        N,
        *mut basic_string<i8>,
        M,
        usize,
        K,
        *mut usize,
        L,
        *const [i8; N],
        *const [i8; M],
        *mut usize,
        *const [i8; K],
        T,
        *const [i8; L],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; N],
        args_2: Self,
        args_3: *const [i8; M],
        args_4: *mut usize,
        args_5: *const [i8; K],
        args_6: *mut usize,
        args_7: *const [i8; L],
    ) {
        to_string_usize_ref::<N, M, K, L>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_10<
        7,
        10,
        basic_string<i8>,
        6,
        10,
        *mut basic_string<i8>,
        11,
        *const [i8; 7],
        *const [i8; 10],
        *const basic_string<i8>,
        *const [i8; 6],
        *const [i8; 10],
        basic_string<i8>,
        *const [i8; 11],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 10],
        args_4: *const basic_string<i8>,
        args_5: *const [i8; 6],
        args_6: *mut usize,
        args_7: *const [i8; 10],
        args_8: Self,
        args_9: *const [i8; 11],
    ) {
        to_string_string_usize_ref_string_basic_string(
            ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ToString_4<
        7,
        *const basic_string<i8>,
        12,
        ResidueClass,
        9,
        *mut usize,
        15,
        *const [i8; 7],
        *const [i8; 12],
        *mut ResidueClass,
        *const [i8; 9],
        usize,
        *const [i8; 15],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 12],
        args_4: *mut ResidueClass,
        args_5: *const [i8; 9],
        args_6: *mut usize,
        args_7: *const [i8; 15],
    ) {
        to_string_residue_class(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToString_4<
        7,
        *const basic_string<i8>,
        N,
        usize,
        M,
        *mut usize,
        K,
        *const [i8; 7],
        *const [i8; N],
        T,
        *const [i8; M],
        T,
        *const [i8; K],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; N],
        args_4: *mut usize,
        args_5: *const [i8; M],
        args_6: *mut usize,
        args_7: *const [i8; K],
    ) {
        to_string_3::<N, M, K>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_11<
        *const [i8; 7],
        *const basic_string<i8>,
        [i8; 17],
        *mut usize,
        [i8; 5],
        *mut basic_string<i8>,
        [i8; 19],
        *const basic_string<i8>,
        *const [i8; 17],
        *const [i8; 5],
        *const [i8; 19],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 17],
        args_4: *mut usize,
        args_5: *const [i8; 5],
        args_6: Self,
        args_7: *const [i8; 19],
        args_8: *const basic_string<i8>,
    ) {
        to_string_usize_ref_string_ref(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl
    ToString_4<
        7,
        *const basic_string<i8>,
        21,
        *const i8,
        9,
        *mut basic_string<i8>,
        11,
        *const [i8; 7],
        *const [i8; 21],
        *const i8,
        *const [i8; 9],
        basic_string<i8>,
        *const [i8; 11],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 21],
        args_4: *mut *const i8,
        args_5: *const [i8; 9],
        args_6: Self,
        args_7: *const [i8; 11],
    ) {
        to_string_str_string(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_4<
        7,
        *const basic_string<i8>,
        22,
        basic_string_view<i8, CharTraitsI8>,
        10,
        *mut basic_string_view<i8, CharTraitsI8>,
        11,
        *const [i8; 7],
        *const [i8; 22],
        basic_string_view<i8, CharTraitsI8>,
        *const [i8; 10],
        basic_string_view<i8, CharTraitsI8>,
        *const [i8; 11],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 22],
        args_4: *mut basic_string_view<i8, CharTraitsI8>,
        args_5: *const [i8; 10],
        args_6: *mut basic_string_view<i8, CharTraitsI8>,
        args_7: *const [i8; 11],
    ) {
        to_string_string_view_string_view(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_4<
        7,
        *const basic_string<i8>,
        3,
        *const i8,
        10,
        *mut *const i8,
        11,
        *const [i8; 7],
        *const [i8; 3],
        *const i8,
        *const [i8; 10],
        *const i8,
        *const [i8; 11],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 3],
        args_4: *mut *const i8,
        args_5: *const [i8; 10],
        args_6: *mut *const i8,
        args_7: *const [i8; 11],
    ) {
        to_string_str_str(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_4<
        7,
        *const basic_string<i8>,
        43,
        bool,
        15,
        *const bool,
        2,
        *const [i8; 7],
        *const [i8; 43],
        *mut bool,
        *const [i8; 15],
        *const bool,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 43],
        args_4: *mut bool,
        args_5: *const [i8; 15],
        args_6: *const bool,
        args_7: *const [i8; 2],
    ) {
        to_string_bool(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ToString_2<
        7,
        *const basic_string<i8>,
        57,
        *mut VectorTypePtrAllocator,
        2,
        *const [i8; 7],
        *const basic_string<i8>,
        *const [i8; 57],
        *mut VectorTypePtrAllocator,
        *const [i8; 2],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 57],
        args_4: *mut VectorTypePtrAllocator,
        args_5: *const [i8; 2],
    ) {
        to_string_type_ptr_vector_ref(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_15<
        7,
        65,
        *mut usize,
        5,
        usize,
        13,
        [i8; 5],
        *mut usize,
        *const [i8; 7],
        *const [i8; 65],
        usize,
        *const [i8; 5],
        *mut usize,
        *const [i8; 13],
        *mut usize,
        *const [i8; 5],
        usize,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; 65],
        args_4: *mut usize,
        args_5: *const [i8; 5],
        args_6: *mut usize,
        args_7: *const [i8; 13],
        args_8: *mut usize,
        args_9: *const [i8; 5],
        args_10: *mut usize,
    ) {
        to_string_usize_string(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl
    ToString_2<
        7,
        *mut basic_string<i8>,
        6,
        *mut usize,
        33,
        *const [i8; 7],
        *mut basic_string<i8>,
        *const [i8; 6],
        *mut usize,
        *const [i8; 33],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 7],
        args_2: Self,
        args_3: *const [i8; 6],
        args_4: *mut usize,
        args_5: *const [i8; 33],
    ) {
        to_string_usize_ref_i8(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl
    ToString_16<
        9,
        *mut basic_string<i8>,
        60,
        15,
        *mut Identifier,
        176,
        *const [i8; 9],
        *const [i8; 60],
        *const [i8; 15],
        *mut *mut Identifier,
        *const [i8; 176],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const [i8; 9],
        args_2: Self,
        args_3: *const [i8; 60],
        args_4: *const Type,
        args_5: *const [i8; 15],
        args_6: *mut *mut Identifier,
        args_7: *const [i8; 176],
    ) {
        to_string_type_identifier(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ToString<*mut *const i8, *const [i8; 37], *mut *const i8, *const [i8; 12], *mut *const i8, *const [i8; 12]>
    for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *mut *const i8,
        args_2: *const [i8; 37],
        args_3: *mut *const i8,
        args_4: *const [i8; 12],
    ) {
        to_string_i8_array_str(ret, args, args_2, args_3, args_4)
    }
}

impl
    ToString_3<
        *const basic_string<i8>,
        *const [i8; 3],
        basic_string<i8>,
        *const [i8; 20],
        *const basic_string<i8>,
        *const [i8; 21],
        *const basic_string<i8>,
        *const [i8; 20],
        *const [i8; 21],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: *const basic_string<i8>,
        args_2: *const [i8; 3],
        args_3: *const basic_string<i8>,
        args_4: *const [i8; 20],
        args_5: *const basic_string<i8>,
        args_6: *const [i8; 21],
    ) {
        to_string_i8_array_string_string(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ToString_6<ClassType, [i8; 54], *const ClassType, *const [i8; 54]> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const ClassType, args_2: *const [i8; 54]) {
        to_string_i8_array_class_type(ret, args, args_2)
    }
}

impl ToString_6<Type, [i8; 55], *const Type, *const [i8; 55]> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: *const Type, args_2: *const [i8; 55]) {
        to_string_i8_array_type(ret, args, args_2)
    }
}

impl
    ToString_3<
        *mut basic_string<i8>,
        *const [i8; 3],
        basic_string<i8>,
        *const [i8; 35],
        *const basic_string<i8>,
        *const [i8; 17],
        *const basic_string<i8>,
        *const [i8; 35],
        *const [i8; 17],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Self,
        args_2: *const [i8; 3],
        args_3: *const basic_string<i8>,
        args_4: *const [i8; 35],
        args_5: *const basic_string<i8>,
        args_6: *const [i8; 17],
    ) {
        to_string_i8_array_string_string_ref(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    ToString_11<
        *mut basic_string<i8>,
        *const [i8; 3],
        basic_string<i8>,
        *const [i8; 35],
        basic_string<i8>,
        *const [i8; 45],
        basic_string<i8>,
        *const [i8; 2],
        *const basic_string<i8>,
        *const basic_string<i8>,
        *const basic_string<i8>,
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Self,
        args_2: *const [i8; 3],
        args_3: *const basic_string<i8>,
        args_4: *const [i8; 35],
        args_5: *const basic_string<i8>,
        args_6: *const [i8; 45],
        args_7: *const basic_string<i8>,
        args_8: *const [i8; 2],
    ) {
        to_string_i8_array_string_string_ref_2(ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl<T: Copy> ToString_12<*mut basic_string<i8>, T> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Self) { to_string_2(ret, args) }
}

impl<const N: usize>
    ToString<
        *mut basic_string<i8>,
        *const [i8; 2],
        *const basic_string<i8>,
        *const [i8; N],
        basic_string<i8>,
        *const [i8; N],
    > for *mut basic_string<i8>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Self,
        args_2: *const [i8; 2],
        args_3: *const basic_string<i8>,
        args_4: *const [i8; N],
    ) {
        to_string_i8_array_string_move::<N>(ret, args, args_2, args_3, args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageBuilder {
    pub message: TorqueMessage,
    pub extra_messages: VectorTorqueMessage,
}

impl MessageBuilder {
    #[inline]
    pub unsafe fn position(this: *mut Self, mut position: SourcePosition) -> *mut Self {
        optional::<SourcePosition>::assign_v_source_position(&raw mut (*this).message.position, &raw mut position);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // This will also get called in case the error is thrown.
        Self::report(this);
        VectorTorqueMessage::destroy_8(&raw mut (*this).extra_messages);
        TorqueMessage::destroy(&raw mut (*this).message);
    }
}

impl rt::Destroy for MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MessageBuilder) {
        let _hidden = rt::hide_thrown();
        MessageBuilder::destroy(this)
    }
}

/// Used for throwing exceptions. Retrieve TorqueMessage from the contextual
/// for specific error information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueAbortCompilation {
    pub _empty: u8,
}

pub unsafe fn message<T: Copy, Args0: Copy>(ret: *mut MessageBuilder, kind: TorqueMessageKind, args: T)
where
    *mut basic_string<i8>: ToString_12<T, Args0>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_12<T, Args0>>::to_string(t.p(), args);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_4<T: Copy, Args1: Copy, Args2: Copy, U: Copy, Args0: Copy, Args3: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: T,
    args_3: Args1,
    args_4: Args2,
    args_5: U,
) where
    *mut basic_string<i8>: ToString<T, Args1, Args2, U, Args0, Args3>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString<T, Args1, Args2, U, Args0, Args3>>::to_string(
                    t.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_3<Args0: Copy, Args1: Copy, T: Copy, U: Copy, Args4: Copy, V: Copy, Args3: Copy, Args5: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: Args0,
    args_3: Args1,
    args_4: *const T,
    args_5: U,
    args_6: Args4,
    args_7: V,
) where
    *mut basic_string<i8>: ToString_3<Args0, Args1, T, U, Args4, V, *const T, Args3, Args5>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_3<Args0, Args1, T, U, Args4, V, *const T, Args3, Args5>>::to_string(
                    t.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_5<T: Copy, U: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const T,
    args_3: *const U,
) where
    *mut basic_string<i8>: ToString_6<T, U, *const T, *const U>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(<*mut basic_string<i8> as ToString_6<T, U, *const T, *const U>>::to_string(
                    t.p(),
                    args,
                    args_3
                ));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_i8_2<const N: usize, T: Copy, Args1: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: T,
) where
    *mut basic_string<i8>: ToString_7<N, T, *const [i8; N], Args1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_7<N, T, *const [i8; N], Args1>>::to_string(t.p(), args, args_3);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_string(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; 11],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 2],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 3],
    args_7: *mut usize,
    args_8: *const [i8; 12],
    args_9: *mut usize,
    args_10: *const [i8; 10],
    args_11: *const i32,
    args_12: *const [i8; 5],
    args_13: *const i32,
    args_14: *const [i8; 11],
) {
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                to_string_string_ref_usize(
                    t.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                    args_12,
                    args_13,
                    args_14,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_i8<
    const N: usize,
    Args1: Copy,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    Args3: Copy,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: Args1,
    args_4: *const [i8; M],
    args_5: T,
    args_6: *const [i8; K],
    args_7: U,
) where
    *mut basic_string<i8>:
        ToString_9<N, Args1, M, T, K, U, *const [i8; N], *const [i8; M], Args3, *const [i8; K], Args5>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(<*mut basic_string<i8> as ToString_9<
                    N,
                    Args1,
                    M,
                    T,
                    K,
                    U,
                    *const [i8; N],
                    *const [i8; M],
                    Args3,
                    *const [i8; K],
                    Args5,
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6, args_7));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_4<const N: usize, T: Copy, Args2: Copy, Args1: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: T,
    args_4: Args2,
) where
    *mut basic_string<i8>: ToString_5<N, T, Args2, *const [i8; N], Args1>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_5<N, T, Args2, *const [i8; N], Args1>>::to_string(
                    t.p(),
                    args,
                    args_3,
                    args_4,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_usize<
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    const N2: usize,
    Args7: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *const T,
    args_6: *const [i8; K],
    args_7: *mut usize,
    args_8: *const [i8; L],
    args_9: U,
    args_10: *const [i8; N2],
) where
    *mut basic_string<i8>: ToString_10<
            N,
            M,
            T,
            K,
            L,
            U,
            N2,
            *const [i8; N],
            *const [i8; M],
            *const T,
            *const [i8; K],
            *const [i8; L],
            Args7,
            *const [i8; N2],
        >,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_10<
                    N,
                    M,
                    T,
                    K,
                    L,
                    U,
                    N2,
                    *const [i8; N],
                    *const [i8; M],
                    *const T,
                    *const [i8; K],
                    *const [i8; L],
                    Args7,
                    *const [i8; N2],
                >>::to_string(
                    t.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_2<
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    Args1: Copy,
    Args3: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: T,
    args_4: *const [i8; M],
    args_5: U,
    args_6: *const [i8; K],
) where
    *mut basic_string<i8>: ToString_2<N, T, M, U, K, *const [i8; N], Args1, *const [i8; M], Args3, *const [i8; K]>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_2<
                    N,
                    T,
                    M,
                    U,
                    K,
                    *const [i8; N],
                    Args1,
                    *const [i8; M],
                    Args3,
                    *const [i8; K],
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_ref<
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
    V: Copy,
    W: Copy,
    Args3: Copy,
    Args7: Copy,
    Args9: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: T,
    args_6: *const [i8; K],
    args_7: *mut U,
    args_8: *const [i8; L],
    args_9: *mut U,
    args_10: *const V,
    args_11: W,
) where
    *mut basic_string<i8>: ToString_15<
            N,
            M,
            T,
            K,
            U,
            L,
            V,
            W,
            *const [i8; N],
            *const [i8; M],
            Args3,
            *const [i8; K],
            *mut U,
            *const [i8; L],
            Args7,
            *const V,
            Args9,
        >,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_15<
                    N,
                    M,
                    T,
                    K,
                    U,
                    L,
                    V,
                    W,
                    *const [i8; N],
                    *const [i8; M],
                    Args3,
                    *const [i8; K],
                    *mut U,
                    *const [i8; L],
                    Args7,
                    *const V,
                    Args9,
                >>::to_string(
                    t.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_type_torque_message_kind<const N: usize, Args1: Copy, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: Args1,
    args_4: *const [i8; M],
    args_5: *const Type,
) where
    *mut basic_string<i8>: ToString_13<N, Args1, M, *const [i8; N], *const [i8; M]>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(
                    <*mut basic_string<i8> as ToString_13<N, Args1, M, *const [i8; N], *const [i8; M]>>::to_string(
                        t.p(),
                        args,
                        args_3,
                        args_4,
                        args_5
                    )
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_3<const N: usize, Args1: Copy, const M: usize, T: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: Args1,
    args_4: *const [i8; M],
    args_5: *const T,
    args_6: *const [i8; 2],
) where
    *mut basic_string<i8>: ToString_8<N, Args1, M, T, *const [i8; N], *const [i8; M], *const T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(<*mut basic_string<i8> as ToString_8<
                    N,
                    Args1,
                    M,
                    T,
                    *const [i8; N],
                    *const [i8; M],
                    *const T,
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_i8<const N: usize, T: Copy, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: *const T,
    args_4: *const [i8; M],
) where
    *mut basic_string<i8>: ToString_14<N, T, M, *const [i8; N], *const T, *const [i8; M]>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(<*mut basic_string<i8> as ToString_14<N, T, M, *const [i8; N], *const T, *const [i8; M]>>::to_string(t.p(), args, args_3, args_4));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind<
    const N: usize,
    Args1: Copy,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
    Args3: Copy,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: Args1,
    args_4: *const [i8; M],
    args_5: *mut T,
    args_6: *const [i8; K],
    args_7: U,
    args_8: *const [i8; L],
) where
    *mut basic_string<i8>: ToString_4<
            N,
            Args1,
            M,
            T,
            K,
            U,
            L,
            *const [i8; N],
            *const [i8; M],
            Args3,
            *const [i8; K],
            Args5,
            *const [i8; L],
        >,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_4<
                    N,
                    Args1,
                    M,
                    T,
                    K,
                    U,
                    L,
                    *const [i8; N],
                    *const [i8; M],
                    Args3,
                    *const [i8; K],
                    Args5,
                    *const [i8; L],
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_2<Args0: Copy, Args1: Copy, T: Copy, Args3: Copy, U: Copy, Args5: Copy, V: Copy, Args7: Copy>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: Args0,
    args_3: Args1,
    args_4: *const T,
    args_5: Args3,
    args_6: *const U,
    args_7: Args5,
    args_8: *const V,
    args_9: Args7,
) where
    *mut basic_string<i8>: ToString_11<Args0, Args1, T, Args3, U, Args5, V, Args7, *const T, *const U, *const V>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                <*mut basic_string<i8> as ToString_11<
                    Args0,
                    Args1,
                    T,
                    Args3,
                    U,
                    Args5,
                    V,
                    Args7,
                    *const T,
                    *const U,
                    *const V,
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_type_i8<
    const N: usize,
    Args1: Copy,
    const M: usize,
    const K: usize,
    T: Copy,
    const L: usize,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; N],
    args_3: Args1,
    args_4: *const [i8; M],
    args_5: *const Type,
    args_6: *const [i8; K],
    args_7: *mut T,
    args_8: *const [i8; L],
) where
    *mut basic_string<i8>:
        ToString_16<N, Args1, M, K, T, L, *const [i8; N], *const [i8; M], *const [i8; K], Args5, *const [i8; L]>,
{
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(<*mut basic_string<i8> as ToString_16<
                    N,
                    Args1,
                    M,
                    K,
                    T,
                    L,
                    *const [i8; N],
                    *const [i8; M],
                    *const [i8; K],
                    Args5,
                    *const [i8; L],
                >>::to_string(t.p(), args, args_3, args_4, args_5, args_6, args_7, args_8));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_string_view(
    ret: *mut MessageBuilder,
    kind: TorqueMessageKind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 3],
    args_5: *mut basic_string_view<i8, CharTraitsI8>,
    args_6: *const [i8; 38],
    args_7: *const Type,
    args_8: *const [i8; 5],
    args_9: *mut basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        MessageBuilder::construct(
            ret,
            {
                rt::ok!(to_string_string_view_type(
                    t.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9
                ));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn error<T: Copy, Args0: Copy>(ret: *mut MessageBuilder, args: T)
where
    *mut basic_string<i8>: ToString_12<T, Args0>,
{
    message::<T, Args0>(ret, TorqueMessageKind::Error, args);
}

pub unsafe fn error_4<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, Args3: Copy>(
    ret: *mut MessageBuilder,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
    args_4: T,
) where
    *mut basic_string<i8>: ToString<Args0, Args1, Args2, T, Args0, Args3>,
{
    message_4::<Args0, Args1, Args2, T, Args0, Args3>(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4);
}

pub unsafe fn error_3<Args0: Copy, Args1: Copy, T: Copy, U: Copy, Args4: Copy, V: Copy, Args3: Copy, Args5: Copy>(
    ret: *mut MessageBuilder,
    args: Args0,
    args_2: Args1,
    args_3: *const T,
    args_4: U,
    args_5: Args4,
    args_6: V,
) where
    *mut basic_string<i8>: ToString_3<Args0, Args1, T, U, Args4, V, *const T, Args3, Args5>,
{
    message_3::<Args0, Args1, T, U, Args4, V, Args3, Args5>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
    );
}

pub unsafe fn error_5<T: Copy, U: Copy>(ret: *mut MessageBuilder, args: *const T, args_2: *const U)
where
    *mut basic_string<i8>: ToString_6<T, U, *const T, *const U>,
{
    rt::ok!(message_5::<T, U>(ret, TorqueMessageKind::Error, args, args_2));
}

pub unsafe fn error_i8_5<const N: usize, T: Copy, Args1: Copy>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: T,
) where
    *mut basic_string<i8>: ToString_7<N, T, *const [i8; N], Args1>,
{
    message_i8_2::<N, T, Args1>(ret, TorqueMessageKind::Error, args, args_2);
}

pub unsafe fn error_string(
    ret: *mut MessageBuilder,
    args: *const [i8; 11],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 2],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    message_string(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
        args_11,
        args_12,
        args_13,
    );
}

pub unsafe fn error_i8<
    const N: usize,
    Args1: Copy,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    Args3: Copy,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: T,
    args_5: *const [i8; K],
    args_6: U,
) where
    *mut basic_string<i8>:
        ToString_9<N, Args1, M, T, K, U, *const [i8; N], *const [i8; M], Args3, *const [i8; K], Args5>,
{
    rt::ok!(message_i8::<N, Args1, M, T, K, U, Args3, Args5>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6
    ));
}

pub unsafe fn error_i8_6<const N: usize, T: Copy, const M: usize, Args1: Copy>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: T,
    args_3: *const [i8; M],
) where
    *mut basic_string<i8>: ToString_5<N, T, *const [i8; M], *const [i8; N], Args1>,
{
    message_torque_message_kind_4::<N, T, *const [i8; M], Args1>(ret, TorqueMessageKind::Error, args, args_2, args_3);
}

pub unsafe fn error_usize<
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    const N2: usize,
    Args7: Copy,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const T,
    args_5: *const [i8; K],
    args_6: *mut usize,
    args_7: *const [i8; L],
    args_8: U,
    args_9: *const [i8; N2],
) where
    *mut basic_string<i8>: ToString_10<
            N,
            M,
            T,
            K,
            L,
            U,
            N2,
            *const [i8; N],
            *const [i8; M],
            *const T,
            *const [i8; K],
            *const [i8; L],
            Args7,
            *const [i8; N2],
        >,
{
    message_usize::<N, M, T, K, L, U, N2, Args7>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn error_i8_3<const N: usize, T: Copy, const M: usize, U: Copy, const K: usize, Args1: Copy, Args3: Copy>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: T,
    args_3: *const [i8; M],
    args_4: U,
    args_5: *const [i8; K],
) where
    *mut basic_string<i8>: ToString_2<N, T, M, U, K, *const [i8; N], Args1, *const [i8; M], Args3, *const [i8; K]>,
{
    message_torque_message_kind_2::<N, T, M, U, K, Args1, Args3>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
    );
}

pub unsafe fn error_ref<
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
    V: Copy,
    W: Copy,
    Args3: Copy,
    Args7: Copy,
    Args9: Copy,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: T,
    args_5: *const [i8; K],
    args_6: *mut U,
    args_7: *const [i8; L],
    args_8: *mut U,
    args_9: *const V,
    args_10: W,
) where
    *mut basic_string<i8>: ToString_15<
            N,
            M,
            T,
            K,
            U,
            L,
            V,
            W,
            *const [i8; N],
            *const [i8; M],
            Args3,
            *const [i8; K],
            *mut U,
            *const [i8; L],
            Args7,
            *const V,
            Args9,
        >,
{
    message_ref::<N, M, T, K, U, L, V, W, Args3, Args7, Args9>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
    );
}

pub unsafe fn error_type_2<const N: usize, Args1: Copy, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const Type,
) where
    *mut basic_string<i8>: ToString_13<N, Args1, M, *const [i8; N], *const [i8; M]>,
{
    rt::ok!(message_type_torque_message_kind::<N, Args1, M>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4
    ));
}

pub unsafe fn error_i8_4<const N: usize, Args1: Copy, const M: usize, T: Copy>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const T,
    args_5: *const [i8; 2],
) where
    *mut basic_string<i8>: ToString_8<N, Args1, M, T, *const [i8; N], *const [i8; M], *const T>,
{
    rt::ok!(message_torque_message_kind_3::<N, Args1, M, T>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5
    ));
}

pub unsafe fn error_i8_7<const N: usize, T: Copy, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const T,
    args_3: *const [i8; M],
) where
    *mut basic_string<i8>: ToString_14<N, T, M, *const [i8; N], *const T, *const [i8; M]>,
{
    rt::ok!(message_torque_message_kind_i8::<N, T, M>(ret, TorqueMessageKind::Error, args, args_2, args_3));
}

pub unsafe fn error_i8_2<
    const N: usize,
    Args1: Copy,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
    Args3: Copy,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *mut T,
    args_5: *const [i8; K],
    args_6: U,
    args_7: *const [i8; L],
) where
    *mut basic_string<i8>: ToString_4<
            N,
            Args1,
            M,
            T,
            K,
            U,
            L,
            *const [i8; N],
            *const [i8; M],
            Args3,
            *const [i8; K],
            Args5,
            *const [i8; L],
        >,
{
    message_torque_message_kind::<N, Args1, M, T, K, U, L, Args3, Args5>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
}

pub unsafe fn error_2<Args0: Copy, Args1: Copy, T: Copy, Args3: Copy, U: Copy, Args5: Copy, V: Copy, Args7: Copy>(
    ret: *mut MessageBuilder,
    args: Args0,
    args_2: Args1,
    args_3: *const T,
    args_4: Args3,
    args_5: *const U,
    args_6: Args5,
    args_7: *const V,
    args_8: Args7,
) where
    *mut basic_string<i8>: ToString_11<Args0, Args1, T, Args3, U, Args5, V, Args7, *const T, *const U, *const V>,
{
    message_2::<Args0, Args1, T, Args3, U, Args5, V, Args7>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn error_type<
    const N: usize,
    Args1: Copy,
    const M: usize,
    const K: usize,
    T: Copy,
    const L: usize,
    Args5: Copy,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const Type,
    args_5: *const [i8; K],
    args_6: *mut T,
    args_7: *const [i8; L],
) where
    *mut basic_string<i8>:
        ToString_16<N, Args1, M, K, T, L, *const [i8; N], *const [i8; M], *const [i8; K], Args5, *const [i8; L]>,
{
    rt::ok!(message_type_i8::<N, Args1, M, K, T, L, Args5>(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7
    ));
}

pub unsafe fn error_string_view(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut basic_string_view<i8, CharTraitsI8>,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut basic_string_view<i8, CharTraitsI8>,
) {
    rt::ok!(message_string_view(
        ret,
        TorqueMessageKind::Error,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8
    ));
}

pub unsafe fn lint_2<const N: usize>(ret: *mut MessageBuilder, args: *const [i8; N]) {
    message::<*const [i8; N], *const [i8; N]>(ret, TorqueMessageKind::Lint, args);
}

pub unsafe fn lint_3<const N: usize, Args1: Copy, Args2: Copy>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: Args1,
    args_3: Args2,
) where
    *mut basic_string<i8>: ToString_5<N, Args1, Args2, *const [i8; N], Args1>,
{
    message_torque_message_kind_4::<N, Args1, Args2, Args1>(ret, TorqueMessageKind::Lint, args, args_2, args_3);
}

pub unsafe fn lint<const N: usize>(ret: *mut MessageBuilder, args: *const [i8; N], args_2: *mut basic_string<i8>) {
    message_i8_2::<N, *mut basic_string<i8>, *mut basic_string<i8>>(ret, TorqueMessageKind::Lint, args, args_2);
}

pub unsafe fn lint_string_string(
    ret: *mut MessageBuilder,
    args: *const basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 20],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 21],
) {
    message_3::<
        *const basic_string<i8>,
        *const [i8; 3],
        basic_string<i8>,
        *const [i8; 20],
        *const basic_string<i8>,
        *const [i8; 21],
        *const [i8; 20],
        *const [i8; 21],
    >(ret, TorqueMessageKind::Lint, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn lint_string_string_basic_string<const N: usize>(
    ret: *mut MessageBuilder,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 2],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; N],
) {
    message_4::<
        *mut basic_string<i8>,
        *const [i8; 2],
        *const basic_string<i8>,
        *const [i8; N],
        basic_string<i8>,
        *const [i8; N],
    >(ret, TorqueMessageKind::Lint, args, args_2, args_3, args_4);
}

pub unsafe fn report_error<T: Copy, Args0: Copy>(args: T)
where
    *mut basic_string<i8>: ToString_12<T, Args0>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error::<T, Args0>(t.p(), args);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_4<const N: usize, Args1: Copy, const M: usize, T: Copy, Args3: Copy>(
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: T,
) where
    *mut basic_string<i8>: ToString<*const [i8; N], Args1, *const [i8; M], T, *const [i8; N], Args3>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_4::<*const [i8; N], Args1, *const [i8; M], T, Args3>(t.p(), args, args_2, args_3, args_4);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_3<Args0: Copy, Args1: Copy, T: Copy, U: Copy, Args4: Copy, V: Copy, Args5: Copy>(
    args: Args0,
    args_2: Args1,
    args_3: *const T,
    args_4: *const U,
    args_5: Args4,
    args_6: V,
) where
    *mut basic_string<i8>: ToString_3<Args0, Args1, T, *const U, Args4, V, *const T, *const U, Args5>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_3::<Args0, Args1, T, *const U, Args4, V, *const U, Args5>(
                t.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_5<T: Copy, U: Copy>(args: *const T, args_2: *const U)
where
    *mut basic_string<i8>: ToString_6<T, U, *const T, *const U>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_5::<T, U>(t.p(), args, args_2));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_4<const N: usize, T: Copy, Args1: Copy>(args: *const [i8; N], args_2: T)
where
    *mut basic_string<i8>: ToString_7<N, T, *const [i8; N], Args1>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_i8_5::<N, T, Args1>(t.p(), args, args_2);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8<
    const N: usize,
    Args1: Copy,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    Args5: Copy,
>(
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const T,
    args_5: *const [i8; K],
    args_6: U,
) where
    *mut basic_string<i8>:
        ToString_9<N, Args1, M, *const T, K, U, *const [i8; N], *const [i8; M], *const T, *const [i8; K], Args5>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_i8::<N, Args1, M, *const T, K, U, *const T, Args5>(
                t.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6
            ));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_usize<
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    const N2: usize,
>(
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const T,
    args_5: *const [i8; K],
    args_6: *mut usize,
    args_7: *const [i8; L],
    args_8: *const U,
    args_9: *const [i8; N2],
) where
    *mut basic_string<i8>: ToString_10<
            N,
            M,
            T,
            K,
            L,
            *const U,
            N2,
            *const [i8; N],
            *const [i8; M],
            *const T,
            *const [i8; K],
            *const [i8; L],
            *const U,
            *const [i8; N2],
        >,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_usize::<N, M, T, K, L, *const U, N2, *const U>(
                t.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            );
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_5<const N: usize, T: Copy, const M: usize, Args1: Copy>(
    args: *const [i8; N],
    args_2: T,
    args_3: *const [i8; M],
) where
    *mut basic_string<i8>: ToString_5<N, T, *const [i8; M], *const [i8; N], Args1>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_i8_6::<N, T, M, Args1>(t.p(), args, args_2, args_3);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_2<
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    Args1: Copy,
    Args3: Copy,
>(
    args: *const [i8; N],
    args_2: T,
    args_3: *const [i8; M],
    args_4: U,
    args_5: *const [i8; K],
) where
    *mut basic_string<i8>: ToString_2<N, T, M, U, K, *const [i8; N], Args1, *const [i8; M], Args3, *const [i8; K]>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_i8_3::<N, T, M, U, K, Args1, Args3>(t.p(), args, args_2, args_3, args_4, args_5);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_string(
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 48],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 21],
    args_8: *mut basic_string<i8>,
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_ref::<
                14,
                14,
                *const basic_string<i8>,
                48,
                basic_string<i8>,
                21,
                basic_string<i8>,
                *const [i8; 2],
                *const basic_string<i8>,
                basic_string<i8>,
                *const [i8; 2],
            >(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10);
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_type<const N: usize, Args1: Copy, const M: usize>(
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const Type,
) where
    *mut basic_string<i8>: ToString_13<N, Args1, M, *const [i8; N], *const [i8; M]>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_type_2::<N, Args1, M>(t.p(), args, args_2, args_3, args_4));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_3<const N: usize, Args1: Copy, const M: usize, T: Copy>(
    args: *const [i8; N],
    args_2: Args1,
    args_3: *const [i8; M],
    args_4: *const T,
    args_5: *const [i8; 2],
) where
    *mut basic_string<i8>: ToString_8<N, Args1, M, T, *const [i8; N], *const [i8; M], *const T>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_i8_4::<N, Args1, M, T>(t.p(), args, args_2, args_3, args_4, args_5));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_6<const N: usize, T: Copy, const M: usize>(
    args: *const [i8; N],
    args_2: *const T,
    args_3: *const [i8; M],
) where
    *mut basic_string<i8>: ToString_14<N, T, M, *const [i8; N], *const T, *const [i8; M]>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_i8_7::<N, T, M>(t.p(), args, args_2, args_3));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_2<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Args7: Copy>(
    args: Args0,
    args_2: Args1,
    args_3: *const T,
    args_4: *const U,
    args_5: *const V,
    args_6: *const W,
    args_7: *const X,
    args_8: Args7,
) where
    *mut basic_string<i8>: ToString_11<Args0, Args1, T, *const U, V, *const W, X, Args7, *const T, *const V, *const X>,
{
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_2::<Args0, Args1, T, *const U, V, *const W, X, Args7>(
                t.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
            );
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_type_type(
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            rt::ok!(error_type::<45, *const Type, 21, 16, usize, 2, usize>(
                t.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7
            ));
            t.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn report_error_type_ptr_vector_ref(
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 57],
    args_4: *mut VectorTypePtrAllocator,
    args_5: *const [i8; 2],
) -> ! {
    rt::temp!(t, MessageBuilder);
    {
        MessageBuilder::throw({
            error_i8_3::<
                7,
                *const basic_string<i8>,
                57,
                *mut VectorTypePtrAllocator,
                2,
                *const basic_string<i8>,
                *mut VectorTypePtrAllocator,
            >(t.p(), args, args_2, args_3, args_4, args_5);
            t.live()
        });
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator<T> {
    pub storage: unordered_set<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Deduplicator<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage: unordered_set::<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>::new(
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        unordered_set::<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>::construct_move(
            &raw mut (*this).storage,
            &raw mut (*p1).storage,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        unordered_set::<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>::destroy_4(
            &raw mut (*this).storage,
        );
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, x: *mut T) -> *const T
    where
        unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>>: rt::Destroy,
        *const T: HashValue,
        T: Eq + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        unordered_set::<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>::insert(
            &raw mut (*this).storage,
            x,
        )
        .first
        .deref()
    }
}

impl<T: Copy> rt::Destroy for Deduplicator<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator<T>) { Deduplicator::<T>::destroy(this) }
}

pub unsafe fn dereference_if_pointer(x: *const Type) -> *const Type { x }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor<T, L> {
    pub list: *const T,
    pub separator: *const basic_string<i8>,
    pub transformer: L,
}

pub type ListPrintAdaptorTypePrintListClosure =
    ListPrintAdaptor<VectorTypePtrAllocator, PrintListClosure<VectorTypePtrAllocator>>;

pub type ListPrintAdaptorTypeFn =
    ListPrintAdaptor<VectorTypePtrAllocator, Option<unsafe fn(*mut basic_string<i8>, *const Type)>>;

pub type ListPrintAdaptorString = ListPrintAdaptor<VectorStringAllocator, PrintListClosure<VectorStringAllocator>>;

#[inline]
pub unsafe fn print_type_3(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptorTypePrintListClosure,
) -> *mut basic_ostream {
    let mut first = true;
    for e in
        rt::each(VectorTypePtrAllocator::begin_const((*l).list).__i, VectorTypePtrAllocator::end_const((*l).list).__i)
    {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        rt::ok!(types::print_type(
            os,
            dereference_if_pointer(PrintListClosure::<VectorTypePtrAllocator>::call(&raw const (*l).transformer, *e))
        ));
    }
    os
}

#[inline]
pub unsafe fn print_generic_parameters<T: Copy, U: Copy>(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptor<vector<T, allocator<T>>, *mut U>,
) -> *mut basic_ostream
where
    U: Call<T>,
{
    let mut first = true;
    for e in rt::each(
        vector::<T, allocator<T>>::begin_const((*l).list).__i,
        vector::<T, allocator<T>>::end_const((*l).list).__i,
    ) {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(os, {
                <U as Call<T>>::call(t.p(), (*l).transformer, e);
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_type(os: *mut basic_ostream, l: *const ListPrintAdaptorTypeFn) -> *mut basic_ostream {
    let mut first = true;
    for e in
        rt::each(VectorTypePtrAllocator::begin_const((*l).list).__i, VectorTypePtrAllocator::end_const((*l).list).__i)
    {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(os, {
                rt::ok!(rt::known((*l).transformer)(t.p(), *e));
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_block(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptor<VectorBlockPtrAllocator_2, *mut PrintCallCsaMacroAndBranchInstructionClosure>,
) -> *mut basic_ostream {
    let mut first = true;
    for e in rt::each(
        VectorBlockPtrAllocator_2::begin_const((*l).list).__i,
        VectorBlockPtrAllocator_2::end_const((*l).list).__i,
    ) {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        basic_ostream::shl_usize(os, PrintCallCsaMacroAndBranchInstructionClosure::call((*l).transformer, *e));
    }
    os
}

#[inline]
pub unsafe fn print_type_2(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptor<VectorTypePtrAllocator, *mut PrintCallIntrinsicInstructionClosure>,
) -> *mut basic_ostream {
    let mut first = true;
    for e in
        rt::each(VectorTypePtrAllocator::begin_const((*l).list).__i, VectorTypePtrAllocator::end_const((*l).list).__i)
    {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        rt::ok!(types::print_type(os, PrintCallIntrinsicInstructionClosure::call((*l).transformer, *e)));
    }
    os
}

#[inline]
pub unsafe fn print_string_string_vector_list_print_adaptor(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptorString,
) -> *mut basic_ostream {
    let mut first = true;
    for e in
        rt::each(VectorStringAllocator::begin_const((*l).list).__i, VectorStringAllocator::end_const((*l).list).__i)
    {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(os, {
                PrintListClosure::<VectorStringAllocator>::call(t.p(), &raw const (*l).transformer, e);
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_string_string_pair_vector_list_print_adaptor(
    os: *mut basic_ostream,
    l: *const ListPrintAdaptor<VectorStringPairAllocatorString, *mut WriteFunctionHeadClosure>,
) -> *mut basic_ostream {
    let mut first = true;
    for e in rt::each(
        VectorStringPairAllocatorString::begin_const((*l).list).__i,
        VectorStringPairAllocatorString::end_const((*l).list).__i,
    ) {
        if first {
            first = false;
        } else {
            print_string(os, (*l).separator);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(os, {
                WriteFunctionHeadClosure::call(t.p(), (*l).transformer, e);
                t.live()
            });
        }
    }
    os
}

pub trait PrintGenericParameters<T, U, T_2, L>: Sized {
    unsafe fn print_generic_parameters(
        os: *mut basic_ostream,
        l: *const ListPrintAdaptor<T_2, L>,
    ) -> *mut basic_ostream;
}

pub trait PrintType<L>: Sized {
    unsafe fn print_type(
        os: *mut basic_ostream,
        l: *const ListPrintAdaptor<VectorTypePtrAllocator, L>,
    ) -> *mut basic_ostream;
}

impl
    PrintGenericParameters<
        GenericParameter,
        PrintGenericCallableClosure,
        VectorGenericParameter,
        *mut PrintGenericCallableClosure,
    > for *mut basic_ostream
{
    #[inline(always)]
    unsafe fn print_generic_parameters(
        os: Self,
        l: *const ListPrintAdaptor<VectorGenericParameter, *mut PrintGenericCallableClosure>,
    ) -> Self {
        print_generic_parameters::<GenericParameter, PrintGenericCallableClosure>(os, l)
    }
}

impl
    PrintGenericParameters<
        basic_string<i8>,
        EmitBlockWithDeclarationsClosure,
        VectorStringAllocator,
        *mut EmitBlockWithDeclarationsClosure,
    > for *mut basic_ostream
{
    #[inline(always)]
    unsafe fn print_generic_parameters(
        os: Self,
        l: *const ListPrintAdaptor<VectorStringAllocator, *mut EmitBlockWithDeclarationsClosure>,
    ) -> Self {
        print_generic_parameters::<basic_string<i8>, EmitBlockWithDeclarationsClosure>(os, l)
    }
}

impl PrintType<Option<unsafe fn(*mut basic_string<i8>, *const Type)>> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_type(os: Self, l: *const ListPrintAdaptorTypeFn) -> Self { print_type(os, l) }
}

impl
    PrintGenericParameters<
        *mut Block,
        PrintCallCsaMacroAndBranchInstructionClosure,
        VectorBlockPtrAllocator_2,
        *mut PrintCallCsaMacroAndBranchInstructionClosure,
    > for *mut basic_ostream
{
    #[inline(always)]
    unsafe fn print_generic_parameters(
        os: Self,
        l: *const ListPrintAdaptor<VectorBlockPtrAllocator_2, *mut PrintCallCsaMacroAndBranchInstructionClosure>,
    ) -> Self {
        print_block(os, l)
    }
}

impl PrintType<*mut PrintCallIntrinsicInstructionClosure> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_type(
        os: Self,
        l: *const ListPrintAdaptor<VectorTypePtrAllocator, *mut PrintCallIntrinsicInstructionClosure>,
    ) -> Self {
        print_type_2(os, l)
    }
}

impl
    PrintGenericParameters<
        PairStringBasicStringConstStringBasicStringConst,
        WriteFunctionHeadClosure,
        VectorStringPairAllocatorString,
        *mut WriteFunctionHeadClosure,
    > for *mut basic_ostream
{
    #[inline(always)]
    unsafe fn print_generic_parameters(
        os: Self,
        l: *const ListPrintAdaptor<VectorStringPairAllocatorString, *mut WriteFunctionHeadClosure>,
    ) -> Self {
        print_string_string_pair_vector_list_print_adaptor(os, l)
    }
}

pub unsafe fn print_list<T: Copy>(
    list: *const vector<T, allocator<T>>,
    separator: *const basic_string<i8>,
) -> ListPrintAdaptor<vector<T, allocator<T>>, PrintListClosure<vector<T, allocator<T>>>> {
    let id = PrintListClosure::<vector<T, allocator<T>>> { _empty: 0, _of: std::marker::PhantomData };
    ListPrintAdaptor::<vector<T, allocator<T>>, PrintListClosure<vector<T, allocator<T>>>> {
        list,
        separator,
        transformer: id,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintListClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl PrintListClosure<VectorTypePtrAllocator> {
    #[inline]
    pub unsafe fn call(this: *const Self, el: *const Type) -> *const Type { el }
}

impl PrintListClosure<VectorStringAllocator> {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, el: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(ret, el);
    }
}

pub unsafe fn print_list_list<T: Copy, U: Copy>(
    list: *const vector<T, allocator<T>>,
    separator: *const basic_string<i8>,
    transformer: U,
) -> ListPrintAdaptor<vector<T, allocator<T>>, U> {
    ListPrintAdaptor::<vector<T, allocator<T>>, U> { list, separator, transformer }
}

pub unsafe fn print_comma_separated_list_list<T: Copy, C: Copy>(
    os: *mut basic_ostream,
    list: *const vector<T, allocator<T>>,
    transform: *mut C,
) where
    *mut basic_ostream: PrintGenericParameters<T, C, vector<T, allocator<T>>, *mut C>,
{
    {
        rt::temp!(t, basic_string<i8>);
        <*mut basic_ostream as PrintGenericParameters<T, C, vector<T, allocator<T>>, *mut C>>::print_generic_parameters(
            os,
            &print_list_list::<T, *mut C>(
                list,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                transform,
            ),
        );
    }
}

pub unsafe fn print_comma_separated_list_list_type<T: Copy>(
    os: *mut basic_ostream,
    list: *const VectorTypePtrAllocator,
    transform: T,
) where
    *mut basic_ostream: PrintType<T>,
{
    {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(<*mut basic_ostream as PrintType<T>>::print_type(
            os,
            &print_list_list::<*const Type, T>(
                list,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                transform
            )
        ));
    }
}

pub unsafe fn print_comma_separated_list_type(os: *mut basic_ostream, list: *const VectorTypePtrAllocator) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(print_type_3(
            os,
            &print_list::<*const Type>(list, {
                <basic_string<i8>>::construct_with_s(t.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        ));
    }
}

pub unsafe fn print_comma_separated_list_string(os: *mut basic_ostream, list: *const VectorStringAllocator) {
    {
        rt::temp!(t, basic_string<i8>);
        print_string_string_vector_list_print_adaptor(
            os,
            &print_list::<basic_string<i8>>(list, {
                <basic_string<i8>>::construct_with_s(t.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BottomOffset {
    pub offset: usize,
}

impl BottomOffset {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).offset = (*this).offset.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn add(self, x: usize) -> Self { Self { offset: self.offset.wrapping_add(x) } }

    #[inline]
    pub unsafe fn sub(self, x: usize) -> Self { Self { offset: self.offset.wrapping_sub(x) } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.offset < other.offset }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.offset == other.offset }
}

#[inline]
pub unsafe fn print_bottom_offset(out: *mut basic_ostream, from_bottom: BottomOffset) -> *mut basic_ostream {
    print_str(basic_ostream::shl_usize(print_str(out, c"BottomOffset{".as_ptr()), from_bottom.offset), c"}".as_ptr())
}

/// An iterator-style range of stack slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackRange {
    pub begin: BottomOffset,
    pub end: BottomOffset,
}

impl StackRange {
    #[inline]
    pub unsafe fn new(begin: BottomOffset, end: BottomOffset) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.begin.eq(other.begin) && self.end.eq(other.end) }

    #[inline]
    pub unsafe fn extend(this: *mut Self, adjacent: Self) { (*this).end = adjacent.end; }

    #[inline]
    pub unsafe fn size(self) -> usize { self.end.offset.wrapping_sub(self.begin.offset) }

    #[inline]
    pub unsafe fn begin(self) -> BottomOffset { self.begin }

    #[inline]
    pub unsafe fn end(self) -> BottomOffset { self.end }
}

#[inline]
pub unsafe fn print_stack_range(out: *mut basic_ostream, range: StackRange) -> *mut basic_ostream {
    print_str(
        print_bottom_offset(
            print_str(print_bottom_offset(print_str(out, c"StackRange{".as_ptr()), range.begin()), c", ".as_ptr()),
            range.end(),
        ),
        c"}".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack<T> {
    pub elements: vector<T, allocator<T>>,
}

impl<T: Copy> Stack<T> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { elements: vector::<T, allocator<T>>::new_move(&raw mut (*p1).elements) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>>: rt::Destroy,
    {
        vector::<T, allocator<T>>::construct_copy_2(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        vector::<T, allocator<T>>::assign_x_vector(&raw mut (*this).elements, &raw const (*p1).elements);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<T, allocator<T>>::destroy_3(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn new() -> Self { Self { elements: vector::<T, allocator<T>>::new() } }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector::<T, allocator<T>>::size(&raw const (*this).elements) }

    #[inline]
    pub unsafe fn peek(this: *const Self, from_bottom: BottomOffset) -> *const T {
        vector::<T, allocator<T>>::at_const_2(&raw const (*this).elements, from_bottom.offset)
    }

    #[inline]
    pub unsafe fn poke(this: *mut Self, from_bottom: BottomOffset, x: T) {
        *vector::<T, allocator<T>>::at_2(&raw mut (*this).elements, from_bottom.offset) = x;
    }

    #[inline]
    pub unsafe fn top_range(this: *const Self, slot_count: usize) -> StackRange {
        StackRange::new(Self::above_top(this).sub(slot_count), Self::above_top(this))
    }

    #[inline]
    pub unsafe fn top(this: *const Self) -> *const T { Self::peek(this, Self::above_top(this).sub(1)) }

    #[inline]
    pub unsafe fn pop(this: *mut Self) -> T {
        let result = *vector::<T, allocator<T>>::back(&raw mut (*this).elements);
        vector::<T, allocator<T>>::pop_back(&raw mut (*this).elements);
        result
    }

    /// The invalid offset above the top element. This is useful for StackRange.
    #[inline]
    pub unsafe fn above_top(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::size(this) } }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn delete_range(this: *mut Self, range: StackRange)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        allocator_traits<allocator<T>>: Construct_3<allocator<T>, T>,
    {
        if range.size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.lt(Self::above_top(this)) {
            *vector::<T, allocator<T>>::index(&raw mut (*this).elements, i.offset.wrapping_sub(range.size())) =
                *vector::<T, allocator<T>>::index(&raw mut (*this).elements, i.offset);
            BottomOffset::inc(&raw mut i);
        }
        vector::<T, allocator<T>>::resize_usize(
            &raw mut (*this).elements,
            vector::<T, allocator<T>>::size(&raw const (*this).elements).wrapping_sub(range.size()),
        );
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T {
        vector::<T, allocator<T>>::data_const(&raw const (*this).elements)
    }
}

impl Stack<*const Type> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorTypePtrAllocator::assign_move_vector_move(&raw mut (*this).elements, &raw mut (*p1).elements);
        this
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, x: *const Type) {
        VectorTypePtrAllocator::push_back_move_move_5(&raw mut (*this).elements, x);
    }

    #[inline]
    pub unsafe fn push_many(this: *mut Self, v: *const VectorTypePtrAllocator) -> StackRange {
        for x in rt::each(VectorTypePtrAllocator::begin_const(v).__i, VectorTypePtrAllocator::end_const(v).__i) {
            Self::push(this, *x);
        }
        Self::top_range(this, VectorTypePtrAllocator::size(v))
    }

    #[inline]
    pub unsafe fn pop_many(ret: *mut VectorTypePtrAllocator, this: *mut Self, count: usize) {
        *ret = VectorTypePtrAllocator::new();
        let _result = rt::guard(ret);
        VectorTypePtrAllocator::reserve_4(ret, count);
        let mut it: __wrap_iter<*mut *const Type> =
            VectorTypePtrAllocator::end(&raw mut (*this).elements).sub(count as isize);
        while !eq_wrap_iter::<*const Type>(it, VectorTypePtrAllocator::end(&raw mut (*this).elements)) {
            VectorTypePtrAllocator::push_back_move_move_5(ret, *it.deref());
            __wrap_iter::<*mut *const Type>::inc_2(&raw mut it);
        }
        VectorTypePtrAllocator::resize_usize(
            &raw mut (*this).elements,
            VectorTypePtrAllocator::size(&raw const (*this).elements).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).elements, &raw const (*other).elements)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Type { VectorTypePtrAllocator::data(&raw mut (*this).elements) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Type {
        Self::begin(this).add(VectorTypePtrAllocator::size(&raw const (*this).elements))
    }
}

impl Stack<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, p1: *const Self) {
        VectorStringAllocator::construct_copy_3(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorStringAllocator::assign_move_vector_move_2(&raw mut (*this).elements, &raw mut (*p1).elements);
        this
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { VectorStringAllocator::destroy_8(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn poke_string(this: *mut Self, from_bottom: BottomOffset, x: *mut basic_string<i8>) {
        <basic_string<i8>>::assign_move(VectorStringAllocator::at_2(&raw mut (*this).elements, from_bottom.offset), x);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, x: *mut basic_string<i8>) {
        VectorStringAllocator::push_back_move_move_8(&raw mut (*this).elements, x);
    }

    #[inline]
    pub unsafe fn push_many(this: *mut Self, v: *const VectorStringAllocator) -> StackRange {
        for x in rt::each(VectorStringAllocator::begin_const(v).__i, VectorStringAllocator::end_const(v).__i) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::push(this, {
                    <basic_string<i8>>::construct_copy(t.p(), x);
                    t.live()
                });
            }
        }
        Self::top_range(this, VectorStringAllocator::size(v))
    }

    #[inline]
    pub unsafe fn pop_string(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::construct_move(ret, VectorStringAllocator::back(&raw mut (*this).elements));
        let _result = rt::guard(ret);
        VectorStringAllocator::pop_back_2(&raw mut (*this).elements);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn pop_many(ret: *mut VectorStringAllocator, this: *mut Self, count: usize) {
        *ret = VectorStringAllocator::new();
        let _result = rt::guard(ret);
        VectorStringAllocator::reserve_4(ret, count);
        let mut it: __wrap_iter<*mut basic_string<i8>> =
            VectorStringAllocator::end(&raw mut (*this).elements).sub(count as isize);
        while !eq_wrap_iter::<basic_string<i8>>(it, VectorStringAllocator::end(&raw mut (*this).elements)) {
            VectorStringAllocator::push_back_move_move_8(ret, it.deref());
            __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut it);
        }
        VectorStringAllocator::resize_string(
            &raw mut (*this).elements,
            VectorStringAllocator::size(&raw const (*this).elements).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn delete_range_string(this: *mut Self, range: StackRange) {
        if range.size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.lt(Self::above_top(this)) {
            <basic_string<i8>>::assign_move(
                VectorStringAllocator::index(&raw mut (*this).elements, i.offset.wrapping_sub(range.size())),
                VectorStringAllocator::index(&raw mut (*this).elements, i.offset),
            );
            BottomOffset::inc(&raw mut i);
        }
        VectorStringAllocator::resize_string(
            &raw mut (*this).elements,
            VectorStringAllocator::size(&raw const (*this).elements).wrapping_sub(range.size()),
        );
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const basic_string<i8> {
        Self::begin_const(this).add(VectorStringAllocator::size(&raw const (*this).elements))
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, __x: *mut Self) -> *mut Self;
}

impl<T: Copy> New<*mut Stack<T>, false, (), (), (), false> for Stack<T> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Stack::<T>::new_move(p1) }
}

impl<T: Copy> ConstructCopy<*const Stack<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Stack<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Stack::<T>::construct_copy(this, p1) }
}

impl<T: Copy> modules_fuzztest::AssignMove<*const Stack<T>, (), ()> for Stack<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { Stack::<T>::assign(this, p1) }
}

impl modules_fuzztest::AssignMove<*mut Stack<*const Type>, (), ()> for Stack<*const Type> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { Stack::<*const Type>::assign_move(this, p1) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for Stack<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Stack::<T>::destroy(this) }
}

impl AssignMove for Stack<basic_string<i8>> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        Stack::<basic_string<i8>>::assign_move(this, p1)
    }
}

impl Stack<DefinitionLocation> {
    #[inline]
    pub unsafe fn push(this: *mut Self, mut x: DefinitionLocation) {
        VectorDefinitionLocation::push_back_move_move_11(&raw mut (*this).elements, &raw mut x);
    }

    #[inline]
    pub unsafe fn pop_many(ret: *mut VectorDefinitionLocation, this: *mut Self, count: usize) {
        *ret = VectorDefinitionLocation::new();
        let _result = rt::guard(ret);
        VectorDefinitionLocation::reserve_4(ret, count);
        let mut it: __wrap_iter<*mut DefinitionLocation> =
            VectorDefinitionLocation::end(&raw mut (*this).elements).sub(count as isize);
        while !eq_wrap_iter::<DefinitionLocation>(it, VectorDefinitionLocation::end(&raw mut (*this).elements)) {
            VectorDefinitionLocation::push_back_move_move_11(ret, it.deref());
            __wrap_iter::<*mut DefinitionLocation>::inc_2(&raw mut it);
        }
        VectorDefinitionLocation::resize_usize(
            &raw mut (*this).elements,
            VectorDefinitionLocation::size(&raw const (*this).elements).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }
}

impl rt::Destroy for Stack<*const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<*const Type>) { Stack::<*const Type>::destroy(this) }
}

impl rt::Destroy for Stack<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<basic_string<i8>>) { Stack::<basic_string<i8>>::destroy_string(this) }
}

impl rt::Destroy for Stack<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<DefinitionLocation>) { Stack::<DefinitionLocation>::destroy(this) }
}

pub static BASE_NAMESPACE_NAME: rt::Const<*const i8> = rt::Const::new(c"base".as_ptr());

pub static TEST_NAMESPACE_NAME: rt::Const<*const i8> = rt::Const::new(c"test".as_ptr());

/// Erase elements of a container that has a constant-time erase function, like
/// std::set or std::list. Calling this on std::vector would have quadratic
/// complexity.
pub unsafe fn erase_if(container: *mut SetType, f: ExtendClosure) {
    let mut it: TreeConstIteratorType = SetType::begin(container);
    while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(it, SetType::end(container)) {
        if ExtendClosure::call(&raw const f, *TreeConstIteratorType::deref::<*const Type>(&raw const it)) {
            it = SetType::erase_type(container, it);
        } else {
            TreeConstIteratorType::inc(&raw mut it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf {
    pub base: basic_streambuf,
    pub buffer: [i8; 64],
}

impl NullStreambuf {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_streambuf::construct(this as *mut basic_streambuf);
        (*this).base.vptr = &raw const NULL_STREAMBUF_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { basic_streambuf::destroy(this as *mut basic_streambuf); }

    #[inline]
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        basic_streambuf::setp(
            this as *mut basic_streambuf,
            &raw mut (*this).buffer as *mut i8,
            (&raw mut (*this).buffer as *mut i8).add(size_of::<[i8; 64]>()),
        );
        if c == CharTraitsI8::eof() { 0 } else { c }
    }
}

pub static NULL_STREAMBUF_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque13NullStreambufE", BASIC_STREAMBUF_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambufVtable {
    pub destroy: unsafe extern "C" fn(*mut NullStreambuf),
    pub delete: unsafe extern "C" fn(*mut NullStreambuf),
    pub imbue: unsafe extern "C" fn(*mut NullStreambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> *mut basic_streambuf,
    pub seekoff: unsafe extern "C" fn(*mut NullStreambuf, i64, ios_base_seekdir, u32) -> fpos,
    pub seekpos: unsafe extern "C" fn(*mut NullStreambuf, fpos, u32) -> fpos,
    pub sync: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut NullStreambuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut NullStreambuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
}

impl rt::Destroy for NullStreambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullStreambuf) { NullStreambuf::destroy(this) }
}

unsafe extern "C" fn null_streambuf_vtable_destroy(p0: *mut NullStreambuf) { NullStreambuf::destroy(p0) }
unsafe extern "C" fn null_streambuf_vtable_delete(p0: *mut NullStreambuf) {
    NullStreambuf::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn null_streambuf_vtable_imbue(p0: *mut NullStreambuf, p1: *const locale) {
    basic_streambuf::imbue(p0 as *mut basic_streambuf, p1)
}
unsafe extern "C" fn null_streambuf_vtable_setbuf(
    p0: *mut NullStreambuf,
    p1: *mut i8,
    p2: isize,
) -> *mut basic_streambuf {
    basic_streambuf::setbuf(p0 as *mut basic_streambuf, p1, p2)
}
unsafe extern "C" fn null_streambuf_vtable_seekoff(
    p0: *mut NullStreambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> fpos {
    basic_streambuf::seekoff(p0 as *mut basic_streambuf, p1, p2, p3)
}
unsafe extern "C" fn null_streambuf_vtable_seekpos(p0: *mut NullStreambuf, p1: fpos, p2: u32) -> fpos {
    basic_streambuf::seekpos(p0 as *mut basic_streambuf, p1, p2)
}
unsafe extern "C" fn null_streambuf_vtable_sync(p0: *mut NullStreambuf) -> i32 {
    basic_streambuf::sync(p0 as *mut basic_streambuf)
}
unsafe extern "C" fn null_streambuf_vtable_showmanyc(p0: *mut NullStreambuf) -> isize {
    basic_streambuf::showmanyc(p0 as *mut basic_streambuf)
}
unsafe extern "C" fn null_streambuf_vtable_xsgetn(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> isize {
    basic_streambuf::xsgetn(p0 as *mut basic_streambuf, p1, p2)
}
unsafe extern "C" fn null_streambuf_vtable_underflow(p0: *mut NullStreambuf) -> i32 {
    basic_streambuf::underflow(p0 as *mut basic_streambuf)
}
unsafe extern "C" fn null_streambuf_vtable_uflow(p0: *mut NullStreambuf) -> i32 {
    basic_streambuf::uflow(p0 as *mut basic_streambuf)
}
unsafe extern "C" fn null_streambuf_vtable_pbackfail(p0: *mut NullStreambuf, p1: i32) -> i32 {
    basic_streambuf::pbackfail(p0 as *mut basic_streambuf, p1)
}
unsafe extern "C" fn null_streambuf_vtable_xsputn(p0: *mut NullStreambuf, p1: *const i8, p2: isize) -> isize {
    basic_streambuf::xsputn(p0 as *mut basic_streambuf, p1, p2)
}
unsafe extern "C" fn null_streambuf_vtable_overflow(p0: *mut NullStreambuf, p1: i32) -> i32 {
    NullStreambuf::overflow(p0, p1)
}
pub static NULL_STREAMBUF_VTABLE: rt::Const<(rt::VTable<NullStreambufVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NULL_STREAMBUF_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NullStreambufVtable {
        destroy: null_streambuf_vtable_destroy,
        delete: null_streambuf_vtable_delete,
        imbue: null_streambuf_vtable_imbue,
        setbuf: null_streambuf_vtable_setbuf,
        seekoff: null_streambuf_vtable_seekoff,
        seekpos: null_streambuf_vtable_seekpos,
        sync: null_streambuf_vtable_sync,
        showmanyc: null_streambuf_vtable_showmanyc,
        xsgetn: null_streambuf_vtable_xsgetn,
        underflow: null_streambuf_vtable_underflow,
        uflow: null_streambuf_vtable_uflow,
        pbackfail: null_streambuf_vtable_pbackfail,
        xsputn: null_streambuf_vtable_xsputn,
        overflow: null_streambuf_vtable_overflow,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStream {
    pub vptr: *const rt::Table,
    pub buffer: NullStreambuf,
    pub base: basic_ios,
}

impl NullOStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, NULL_O_STREAM_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::destroy(&raw mut (*this).buffer);
        basic_ostream::destroy_base(this as *mut basic_ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base(this, NULL_O_STREAM_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).buffer as *mut basic_streambuf,
        );

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::construct(&raw mut (*this).buffer);
    }
}

pub static NULL_O_STREAM_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11NullOStreamE", BASIC_OSTREAM_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut NullOStream),
    pub delete: unsafe extern "C" fn(*mut NullOStream),
}

impl rt::Destroy for NullOStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullOStream) { NullOStream::destroy(this) }
}

unsafe extern "C" fn null_o_stream_vtt_destroy(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn null_o_stream_vtt_delete(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn null_o_stream_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(136) as *mut basic_ostream)
}
unsafe extern "C" fn null_o_stream_vtt_delete_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(136) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(136) as *mut rt::c_void);
}
static NULL_O_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<BasicOstreamVtable, 1>, rt::VTableOf<BasicIosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [136],
            offset_to_top: 0,
            type_info: BASIC_OSTREAM_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: BasicOstreamVtable { destroy: null_o_stream_vtt_destroy, delete: null_o_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-136],
            offset_to_top: -136,
            type_info: BASIC_OSTREAM_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: BasicIosVtable { destroy: null_o_stream_vtt_destroy_2, delete: null_o_stream_vtt_delete_2 },
        },
    ));
pub static NULL_O_STREAM_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const NULL_O_STREAM_VTABLE.0.0.slots as *const rt::Table,
    &raw const NULL_O_STREAM_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const NULL_O_STREAM_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const NULL_O_STREAM_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn null_o_stream_vtable_destroy(p0: *mut NullOStream) { NullOStream::destroy(p0) }
unsafe extern "C" fn null_o_stream_vtable_delete(p0: *mut NullOStream) {
    NullOStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn null_o_stream_vtable_destroy_2(p0: *mut basic_ios) {
    NullOStream::destroy((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut NullOStream)
}
unsafe extern "C" fn null_o_stream_vtable_delete_2(p0: *mut basic_ios) {
    NullOStream::destroy((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut NullOStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut rt::c_void);
}
pub static NULL_O_STREAM_VTABLE: rt::Const<(rt::VTableOf<NullOStreamVtable, 1>, rt::VTableOf<BasicIosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(NullOStream, base) as isize],
            offset_to_top: 0,
            type_info: NULL_O_STREAM_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: NullOStreamVtable { destroy: null_o_stream_vtable_destroy, delete: null_o_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(NullOStream, base) as isize)],
            offset_to_top: -(offset_of!(NullOStream, base) as isize),
            type_info: NULL_O_STREAM_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: BasicIosVtable { destroy: null_o_stream_vtable_destroy_2, delete: null_o_stream_vtable_delete_2 },
        },
    ));

#[inline]
pub unsafe fn string_starts_with(s: *const basic_string<i8>, prefix: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::size(s) < <basic_string<i8>>::size(prefix) {
        return false;
    }
    {
        rt::temp!(t, basic_string<i8>);
        string::eq(
            {
                <basic_string<i8>>::substr(t.p(), s, 0, <basic_string<i8>>::size(prefix));
                t.live()
            },
            prefix,
        )
    }
}

#[inline]
pub unsafe fn string_ends_with(s: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::size(s) < <basic_string<i8>>::size(suffix) {
        return false;
    }
    {
        rt::temp!(t, basic_string<i8>);
        string::eq(
            {
                <basic_string<i8>>::substr(
                    t.p(),
                    s,
                    <basic_string<i8>>::size(s).wrapping_sub(<basic_string<i8>>::size(suffix)),
                    usize::MAX,
                );
                t.live()
            },
            suffix,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfDefScope {
    pub os: *mut basic_ostream,
    pub d: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceScope {
    pub os: *mut basic_ostream,
    pub d: VectorStringAllocator,
}

impl rt::Destroy for NamespaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceScope) {
        let _hidden = rt::hide_thrown();
        NamespaceScope::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub os: *mut basic_ostream,
    pub d: basic_string<i8>,
}

impl rt::Destroy for IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        IncludeGuardScope::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeObjectMacrosScope {
    pub os: *mut basic_ostream,
}

/// A value of ResidueClass is a congruence class of integers modulo a power
/// of 2.
/// In contrast to common modulo arithmetic, we also allow addition and
/// multiplication of congruence classes with different modulus. In this case, we
/// do an abstract-interpretation style approximation to produce an as small as
/// possible congruence class. ResidueClass is used to represent partial
/// knowledge about offsets and sizes to validate alignment constraints.
/// ResidueClass(x,m) = {y \in Z | x == y mod 2^m} = {x+k2^m | k \in Z} where Z
/// is the set of all integers.
/// Notation: 2^x is 2 to the power of x.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResidueClass {
    /// The value is the representative of the congruence class. It's always
    /// smaller than 2^modulus_log_2.
    pub value: usize,
    /// Base 2 logarithm of the modulus.
    pub modulus_log_2: usize,
}

impl ResidueClass {
    #[inline]
    pub unsafe fn new(value: usize, modulus_log_2: usize) -> Self {
        let mut this = Self { value, modulus_log_2: modulus_log_2.min(Self::MAX_MODULUS_LOG2) };
        if this.modulus_log_2 < Self::MAX_MODULUS_LOG2 {
            this.value = rt::rem(this.value, 1usize.wrapping_shl(this.modulus_log_2 as u32));
        }
        this
    }

    /// 0 modulo 1, in other words, the class of all integers.
    #[inline]
    pub unsafe fn unknown() -> Self { Self::new(0, 0) }

    /// If the modulus corresponds to the size of size_t, it represents a concrete
    /// value.
    #[inline]
    pub unsafe fn single_value(this: *const Self) -> optional<usize> {
        if (*this).modulus_log_2 == Self::MAX_MODULUS_LOG2 {
            return optional::from_v_2((*this).value);
        }
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

#[inline]
pub unsafe fn add(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new((*a).value.wrapping_add((*b).value), (*a).modulus_log_2.min((*b).modulus_log_2))
}

/// Reasoning for the choice of the new modulus:
/// {x+k2^a | k \in Z} * {y+l2^b | l \in Z}
/// = {xy + xl2^b + yk2^a + kl2^(a+b)| k,l \in Z},
/// which is a subset of {xy + k2^c | k \in Z}
/// if 2^c is a common divisor of x2^b, y2^a and hence also of 2^(a+b) since
/// x<2^a and y<2^b.
/// So we use the gcd of x2^b and y2^a as the new modulus.
#[inline]
pub unsafe fn mul(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new(
        (*a).value.wrapping_mul((*b).value),
        (*a).modulus_log_2
            .wrapping_add(ResidueClass::alignment_log2(b))
            .min((*b).modulus_log_2.wrapping_add(ResidueClass::alignment_log2(a))),
    )
}

impl ResidueClass {
    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = add(this, other);
        this
    }

    #[inline]
    pub unsafe fn mul_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = mul(this, other);
        this
    }

    /// size_t values are modulo 2^MAX_MODULUS_LOG2, so we don't consider larger
    /// modulus.
    pub const MAX_MODULUS_LOG2: usize = 8 * size_of::<usize>();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist {
    pub queue: QueueBlock,
    pub contained: UnorderedSetBlock,
}

impl Worklist {
    #[inline]
    pub unsafe fn new() -> Self { Self { queue: QueueBlock::new(), contained: UnorderedSetBlock::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetBlock::destroy_2(&raw mut (*this).contained);
        QueueBlock::destroy_block(&raw mut (*this).queue);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { QueueBlock::empty(&raw const (*this).queue) }

    #[inline]
    pub unsafe fn enqueue(this: *mut Self, value: *mut Block) -> bool {
        if ne_hash_const_iterator::<*mut Block, *mut Block>(
            UnorderedSetBlock::find_block(&raw mut (*this).contained, &raw const value),
            UnorderedSetBlock::end(&raw mut (*this).contained),
        ) {
            return false;
        }
        QueueBlock::push_block(&raw mut (*this).queue, &raw const value);
        UnorderedSetBlock::insert_x_block(&raw mut (*this).contained, &raw const value);
        true
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self) -> *mut Block {
        let value = *QueueBlock::front::<64>(&raw mut (*this).queue);
        QueueBlock::pop_block(&raw mut (*this).queue);
        UnorderedSetBlock::erase_k_block(&raw mut (*this).contained, &raw const value);
        value
    }
}

impl rt::Destroy for Worklist {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist) { Worklist::destroy(this) }
}

pub unsafe fn transform_vector_with_f(
    ret: *mut VectorTypePtrOptionalAllocator,
    v: *const VectorTypePtrAllocator,
    f: TransformVectorClosure,
) {
    *ret = VectorTypePtrOptionalAllocator::new();
    let _result = rt::guard(ret);
    transform_type_ptr_ptr_wrap_iter(
        VectorTypePtrAllocator::begin_const(v),
        VectorTypePtrAllocator::end_const(v),
        back_inserter::<VectorTypePtrOptionalAllocator>(ret),
        f,
    );
    core::mem::forget(_result);
}

pub unsafe fn transform_vector(ret: *mut VectorTypePtrOptionalAllocator, v: *const VectorTypePtrAllocator) {
    transform_vector_with_f(ret, v, TransformVectorClosure { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformVectorClosure {
    pub _empty: u8,
}

impl TransformVectorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const Type) -> optional<*const Type> {
        optional::<*const Type>::from_v_2(x)
    }
}

impl ContextualVariable<TorqueMessages, VectorTorqueMessage> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScope<TorqueMessages, VectorTorqueMessage> {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES.p()
    }
}

pub unsafe fn string_literal_unquote(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::local!(result, basic_stringstream);
    basic_stringstream::construct(result);
    let _result = rt::guard(result);
    let mut i: usize = 1;
    while i < <basic_string<i8>>::length(s).wrapping_sub(1) {
        if *<basic_string<i8>>::index(s, i) == 92 {
            i += 1;
            match *<basic_string<i8>>::index(s, i) as u8 {
                b'n' => {
                    print_i8(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        b'\n' as i8,
                    );
                }
                b'r' => {
                    print_i8(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        13,
                    );
                }
                b't' => {
                    print_i8((result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, 9);
                }
                b'\'' | b'"' | b'\\' => {
                    print_i8(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        *<basic_string<i8>>::index(s, i),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            print_i8(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                *<basic_string<i8>>::index(s, i),
            );
        }
        i = i.wrapping_add(1);
    }
    basic_stringstream::str(ret, result);
}

pub unsafe fn string_literal_quote(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::local!(result, basic_stringstream);
    basic_stringstream::construct(result);
    let _result = rt::guard(result);
    print_i8((result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, b'"' as i8);
    {
        let mut i: usize = 0;
        while i < <basic_string<i8>>::length(s) {
            match *<basic_string<i8>>::index(s, i) as u8 {
                b'\n' => {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"\\n".as_ptr(),
                    );
                }
                b'\r' => {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"\\r".as_ptr(),
                    );
                }
                b'\t' => {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"\\t".as_ptr(),
                    );
                }
                b'"' | b'\\' => {
                    print_i8(
                        print_str(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"\\".as_ptr(),
                        ),
                        *<basic_string<i8>>::index(s, i),
                    );
                }
                _ => {
                    print_i8(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        *<basic_string<i8>>::index(s, i),
                    );
                }
            }
            i += 1;
        }
    }
    print_i8((result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, b'"' as i8);
    basic_stringstream::str(ret, result);
}

pub static FILE_URI_PREFIX: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"file://"));

pub const FILE_URI_PREFIX_LENGTH: i32 = (size_of::<[i8; 8]>() - 1) as i32;

pub unsafe fn hex_char_to_int(c: u8) -> i32 {
    if isdigit(c as i32) != 0 {
        return c as i32 - b'0' as i32;
    }
    if isupper(c as i32) != 0 {
        return c as i32 - b'A' as i32 + 10;
    }
    c as i32 - b'a' as i32 + 10
}

pub unsafe fn file_uri_decode(ret: *mut OptionalStringBasicString, uri: basic_string_view<i8, CharTraitsI8>) {
    // Abort decoding of URIs that don't start with "file://".
    if uri.rfind_str(FILE_URI_PREFIX.p() as *const i8, usize::MAX) != 0 {
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    let path: basic_string_view<i8, CharTraitsI8> = uri.substr(FILE_URI_PREFIX_LENGTH as usize, usize::MAX);
    rt::local!(decoded, basic_ostringstream);
    basic_ostringstream::construct(decoded);
    let _decoded = rt::guard(decoded);
    let mut iter: __wrap_iter<*const i8> = path.begin();
    let end: __wrap_iter<*const i8> = path.end();
    while !eq_wrap_iter_wrap_iter::<i8>(iter, end) {
        'next: {
            let c = *iter.deref();
            // Normal characters are appended.
            if c as u8 != b'%' {
                print_i8(decoded as *mut basic_ostream, c);
                break 'next;
            }
            // If '%' is not followed by at least two hex digits, we abort.
            if distance_4::<__wrap_iter<*const i8>, *const i8>(iter, end) <= 2 {
                *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                return;
            }
            let first = *(*__wrap_iter::<*const i8>::inc(&raw mut iter)).deref() as u8;
            let second = *(*__wrap_iter::<*const i8>::inc(&raw mut iter)).deref() as u8;
            if isxdigit(first as i32) == 0 || isxdigit(second as i32) == 0 {
                *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                return;
            }
            // An escaped hex value needs converting.
            let value = hex_char_to_int(first).wrapping_mul(16).wrapping_add(hex_char_to_int(second)) as u8;
            print_u8(decoded as *mut basic_ostream, value);
        }
        __wrap_iter::<*const i8>::inc(&raw mut iter);
    }
    {
        rt::temp!(t, basic_string<i8>);
        OptionalStringBasicString::construct_from_v(ret, {
            basic_ostringstream::str(t.p(), decoded);
            t.live()
        });
    }
}

impl MessageBuilder {
    pub unsafe fn construct(this: *mut Self, message: *const basic_string<i8>, kind: TorqueMessageKind) {
        TorqueMessage::construct(&raw mut (*this).message);

        (*this).extra_messages = VectorTorqueMessage::new();

        let mut position: optional<SourcePosition> = optional::<SourcePosition>::new();
        if ContextualVariable::<CurrentSourcePosition, SourcePosition>::has_scope() {
            optional::<SourcePosition>::assign_v_source_position(
                &raw mut position,
                ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            );
        }
        {
            rt::temp!(t, TorqueMessage);
            TorqueMessage::assign_move(&raw mut (*this).message, {
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).message, message);
                (*v).position = position;
                (*v).kind = kind;
                t.live()
            });
        }
        if ContextualVariable::<CurrentScope, *mut Scope>::has_scope() {
            // Traverse the parent scopes to find one that was created to represent a
            // specialization of something generic. If we find one, then log it and
            // continue walking the scope tree of the code that requested that
            // specialization. This allows us to collect the stack of locations that
            // caused a specialization.
            let mut scope = *ContextualVariable::<CurrentScope, *mut Scope>::get();
            while !scope.is_null() {
                rt::local!(requester, SpecializationRequester);
                SpecializationRequester::construct_copy(requester, Scope::get_specialization_requester(scope));
                let _requester = rt::guard(requester);
                if !SpecializationRequester::is_none(requester) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, TorqueMessage);
                        VectorTorqueMessage::push_back_move_move_10(&raw mut (*this).extra_messages, {
                            {
                                let v = t_2.p();
                                add_move_str(
                                    &raw mut (*v).message,
                                    {
                                        add_str(
                                            t.p(),
                                            c"Note: in specialization ".as_ptr(),
                                            &raw const (*requester).name,
                                        );
                                        t.live()
                                    },
                                    c" requested here".as_ptr(),
                                );

                                (*v).position = optional::<SourcePosition>::from_v_5(&raw mut (*requester).position);
                                (*v).kind = kind;
                            }
                            t_2.live()
                        });
                    }
                    scope = (*requester).scope;
                } else {
                    scope = Declarable::parent_scope(scope as *const Declarable);
                }
            }
        }
    }

    pub unsafe fn report(this: *const Self) {
        VectorTorqueMessage::push_back_9(
            ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get(),
            &raw const (*this).message,
        );
        for message in rt::each(
            VectorTorqueMessage::begin_const(&raw const (*this).extra_messages).__i,
            VectorTorqueMessage::end_const(&raw const (*this).extra_messages).__i,
        ) {
            VectorTorqueMessage::push_back_9(ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get(), message);
        }
    }

    pub unsafe fn throw(this: *const Self) {
        let thrown = rt::exception::<TorqueAbortCompilation>();
        rt::throw_plain(thrown, &[rt::Kind(c"N2v88internal6torque22TorqueAbortCompilationE", 0)]);
        return rt::nothing();
    }
}

pub unsafe fn contains_underscore(s: basic_string_view<i8, CharTraitsI8>) -> bool {
    if s.empty() {
        return false;
    }
    s.find_str(c"_".as_ptr(), 0) != usize::MAX
}

pub unsafe fn contains_upper_case(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::empty(s) {
        return false;
    }
    any_of(<basic_string<i8>>::begin_const(s), <basic_string<i8>>::end_const(s), ContainsUpperCaseClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsUpperCaseClosure {
    pub _empty: u8,
}

impl ContainsUpperCaseClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> i32 { isupper(c as i32) }
}

impl minimize_command::Call<i8, i32, 0, (), 0> for ContainsUpperCaseClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: i8) -> i32 { ContainsUpperCaseClosure::call(this, c) }
}

/// Torque has some namespace constants that are used like language level
/// keywords, e.g.: 'True', 'Undefined', etc.
/// These do not need to follow the default naming convention for constants.
pub unsafe fn is_keyword_like_name(s: basic_string_view<i8, CharTraitsI8>) -> bool {
    find::<*const i8, basic_string_view<i8, CharTraitsI8>>(
        begin_const::<*const i8, 7>(KEYWORD_LIKE_CONSTANTS.p()),
        end_const::<*const i8, 7>(KEYWORD_LIKE_CONSTANTS.p()),
        &raw const s,
    ) != end_const::<*const i8, 7>(KEYWORD_LIKE_CONSTANTS.p())
}

pub static KEYWORD_LIKE_CONSTANTS: rt::Const<[*const i8; 7]> = rt::Const::new([
    c"True".as_ptr(),
    c"False".as_ptr(),
    c"TheHole".as_ptr(),
    c"TdzHole".as_ptr(),
    c"PromiseHole".as_ptr(),
    c"Null".as_ptr(),
    c"Undefined".as_ptr(),
]);

/// Untagged/MachineTypes like 'int32', 'intptr' etc. follow a 'all-lowercase'
/// naming convention and are those exempt from the normal type convention.
pub unsafe fn is_machine_type(s: *const basic_string<i8>) -> bool {
    find::<*const i8, basic_string<i8>>(
        begin_const::<*const i8, 23>(MACHINE_TYPES.p()),
        end_const::<*const i8, 23>(MACHINE_TYPES.p()),
        s,
    ) != end_const::<*const i8, 23>(MACHINE_TYPES.p())
}

pub static MACHINE_TYPES: rt::Const<[*const i8; 23]> = rt::Const::new([
    c"void".as_ptr(),
    c"never".as_ptr(),
    c"int8".as_ptr(),
    c"uint8".as_ptr(),
    c"int16".as_ptr(),
    c"uint16".as_ptr(),
    c"int31".as_ptr(),
    c"uint31".as_ptr(),
    c"int32".as_ptr(),
    c"uint32".as_ptr(),
    c"int64".as_ptr(),
    c"uint64".as_ptr(),
    c"intptr".as_ptr(),
    c"uintptr".as_ptr(),
    c"float16_raw_bits".as_ptr(),
    c"float32".as_ptr(),
    c"float64".as_ptr(),
    c"float64_or_undefined_or_hole".as_ptr(),
    c"bool".as_ptr(),
    c"string".as_ptr(),
    c"bint".as_ptr(),
    c"char8".as_ptr(),
    c"char16".as_ptr(),
]);

pub unsafe fn is_lower_camel_case(s: basic_string_view<i8, CharTraitsI8>) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.index(0) as u8 == b'_' {
        start = 1;
    }
    islower(*s.index(start) as i32) != 0 && !contains_underscore(s.substr(start, usize::MAX))
}

pub unsafe fn is_upper_camel_case(s: basic_string_view<i8, CharTraitsI8>) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.index(0) as u8 == b'_' {
        start = 1;
    }
    isupper(*s.index(start) as i32) != 0
}

pub unsafe fn is_snake_case(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::empty(s) {
        return false;
    }
    !contains_upper_case(s)
}

pub unsafe fn is_valid_namespace_const_name(s: basic_string_view<i8, CharTraitsI8>) -> bool {
    if s.empty() {
        return false;
    }
    if is_keyword_like_name(s) {
        return true;
    }
    *s.index(0) as u8 == b'k' && is_upper_camel_case(s.substr(1, usize::MAX))
}

pub unsafe fn is_valid_type_name(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::empty(s) {
        return false;
    }
    if is_machine_type(s) {
        return true;
    }
    is_upper_camel_case(<basic_string<i8>>::to_string_view(s))
}

pub unsafe fn capify_string_with_underscores(ret: *mut basic_string<i8>, camellified_string: *const basic_string<i8>) {
    // Special case: JSAbc yields JS_ABC, not JSABC, for any Abc.
    let js_position: usize = <basic_string<i8>>::find_str(camellified_string, c"JS".as_ptr(), 0);
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    let mut previous_was_lower_or_digit = false;
    let mut index: usize = 0;
    while index < <basic_string<i8>>::size(camellified_string) {
        'next: {
            let current = *<basic_string<i8>>::index(camellified_string, index);
            if (previous_was_lower_or_digit && isupper(current as i32) != 0)
                || (js_position != usize::MAX && index == js_position.wrapping_add(2))
            {
                <basic_string<i8>>::add_assign_i8(ret, b'_' as i8);
            }
            if current as u8 == b'.' || current as u8 == b'-' {
                <basic_string<i8>>::add_assign_i8(ret, b'_' as i8);
                previous_was_lower_or_digit = false;
                break 'next;
            }
            <basic_string<i8>>::add_assign_i8(ret, toupper(current as i32) as i8);
            previous_was_lower_or_digit = islower(current as i32) != 0 || isdigit(current as i32) != 0;
        }
        index += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn camelify_string(ret: *mut basic_string<i8>, underscore_string: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    let mut word_beginning = true;
    for mut current in rt::values(
        <basic_string<i8>>::begin_const(underscore_string).__i,
        <basic_string<i8>>::end_const(underscore_string).__i,
    ) {
        if current as u8 == b'_' || current as u8 == b'-' {
            word_beginning = true;
            continue;
        }
        if word_beginning {
            current = toupper(current as i32) as i8;
        }
        <basic_string<i8>>::add_assign_i8(ret, current);
        word_beginning = false;
    }
    core::mem::forget(_result);
}

pub unsafe fn snakeify_string(ret: *mut basic_string<i8>, camel_string: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    let mut previous_was_lower = false;
    for current in
        rt::values(<basic_string<i8>>::begin_const(camel_string).__i, <basic_string<i8>>::end_const(camel_string).__i)
    {
        if previous_was_lower && isupper(current as i32) != 0 {
            <basic_string<i8>>::add_assign_i8(ret, b'_' as i8);
        }
        <basic_string<i8>>::add_assign_i8(ret, tolower(current as i32) as i8);
        previous_was_lower = islower(current as i32) != 0;
    }
    core::mem::forget(_result);
}

pub unsafe fn dashify_string(ret: *mut basic_string<i8>, underscore_string: *const basic_string<i8>) {
    <basic_string<i8>>::construct_copy(ret, underscore_string);
    let _result = rt::guard(ret);
    replace(<basic_string<i8>>::begin(ret), <basic_string<i8>>::end(ret), &(b'_' as i8), &(b'-' as i8));
    core::mem::forget(_result);
}

pub unsafe fn underlinify_path(ret: *mut basic_string<i8>, path: *mut basic_string<i8>) {
    replace(<basic_string<i8>>::begin(path), <basic_string<i8>>::end(path), &(b'-' as i8), &(b'_' as i8));
    replace(<basic_string<i8>>::begin(path), <basic_string<i8>>::end(path), &(b'/' as i8), &(b'_' as i8));
    replace(<basic_string<i8>>::begin(path), <basic_string<i8>>::end(path), &92, &(b'_' as i8));
    replace(<basic_string<i8>>::begin(path), <basic_string<i8>>::end(path), &(b'.' as i8), &(b'_' as i8));
    transform_i8_fn(
        <basic_string<i8>>::begin(path),
        <basic_string<i8>>::end(path),
        <basic_string<i8>>::begin(path),
        Some(toupper),
    );
    <basic_string<i8>>::construct_move(ret, path);
}

pub unsafe fn starts_with_single_underscore(str_: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::length(str_) >= 2
        && *<basic_string<i8>>::index(str_, 0) as u8 == b'_'
        && *<basic_string<i8>>::index(str_, 1) as u8 != b'_'
}

pub unsafe fn replace_file_contents_if_different(
    file_path: *const basic_string<i8>,
    contents: *const basic_string<i8>,
) {
    rt::local!(old_contents_stream, basic_ifstream);
    basic_ifstream::construct_with_s(old_contents_stream, <basic_string<i8>>::c_str(file_path), ios_base::IN);
    let _old_contents_stream = rt::guard(old_contents_stream);
    rt::local!(old_contents, basic_string<i8>);
    <basic_string<i8>>::construct(old_contents);
    let _old_contents = rt::guard(old_contents);
    let mut file_exists = false;
    if basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(old_contents_stream, -3)) {
        file_exists = true;
        let eos: istreambuf_iterator = istreambuf_iterator::new();
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(old_contents, {
                <basic_string<i8>>::construct_with_first_i8_2(
                    t.p(),
                    istreambuf_iterator::from_istream(old_contents_stream as *mut basic_istream),
                    eos,
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        basic_ifstream::close(old_contents_stream);
    }
    if !file_exists || !string::eq(old_contents, contents) {
        rt::local!(new_contents_stream, basic_ofstream);
        basic_ofstream::construct(new_contents_stream);
        let _new_contents_stream = rt::guard(new_contents_stream);
        basic_ofstream::open_str(new_contents_stream, <basic_string<i8>>::c_str(file_path), ios_base::OUT);
        print_string(new_contents_stream as *mut basic_ostream, contents);
        basic_ofstream::close(new_contents_stream);
    }
}

impl IfDefScope {
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, d: *mut basic_string<i8>) {
        (*this).os = os;
        <basic_string<i8>>::construct_move(&raw mut (*this).d, d);

        print_str(print_string(print_str((*this).os, c"#ifdef ".as_ptr()), &raw const (*this).d), c"\n".as_ptr());
    }

    pub unsafe fn destroy(this: *mut Self) {
        print_str(print_string(print_str((*this).os, c"#endif  // ".as_ptr()), &raw const (*this).d), c"\n".as_ptr());
        <basic_string<i8>>::destroy(&raw mut (*this).d);
    }
}

impl NamespaceScope {
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, namespaces: initializer_list<basic_string<i8>>) {
        (*this).os = os;
        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(&raw mut (*this).d, namespaces);

        for s in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).d).__i,
            VectorStringAllocator::end(&raw mut (*this).d).__i,
        ) {
            print_str(print_string(print_str((*this).os, c"namespace ".as_ptr()), s), c" {\n".as_ptr());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        let range: iterator_range<ReverseIteratorString_2> =
            reversed::<*mut VectorStringAllocator, ReverseIteratorString_2, VectorStringAllocator>(&raw mut (*this).d);
        let mut begin: ReverseIteratorString_2 = range.begin();
        let end: ReverseIteratorString_2 = range.end();
        while ne_ptr___wrap_iter::<*mut basic_string<i8>>(begin, end) {
            let ns = begin.deref_4() as *const basic_string<i8>;
            print_str(print_string(print_str((*this).os, c"}  // namespace ".as_ptr()), ns), c"\n".as_ptr());
            ReverseIteratorString_2::inc(&raw mut begin);
        }
        VectorStringAllocator::destroy_8(&raw mut (*this).d);
    }
}

impl IncludeGuardScope {
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, file_name: *mut basic_string<i8>) {
        (*this).os = os;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut (*this).d,
                {
                    add_str_move(t_2.p(), c"V8_GEN_TORQUE_GENERATED_".as_ptr(), {
                        capify_string_with_underscores(t.p(), file_name);
                        t.live()
                    });
                    t_2.live()
                },
                c"_".as_ptr(),
            );
        }

        print_str(print_string(print_str((*this).os, c"#ifndef ".as_ptr()), &raw const (*this).d), c"\n".as_ptr());
        print_str(print_string(print_str((*this).os, c"#define ".as_ptr()), &raw const (*this).d), c"\n\n".as_ptr());
    }

    pub unsafe fn destroy(this: *mut Self) {
        print_str(print_string(print_str((*this).os, c"#endif  // ".as_ptr()), &raw const (*this).d), c"\n".as_ptr());
        <basic_string<i8>>::destroy(&raw mut (*this).d);
    }
}

impl IncludeObjectMacrosScope {
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream) {
        (*this).os = os;
        print_str((*this).os, c"\n// Has to be the last include (doesn't have include guards):\n#include \"src/objects/object-macros.h\"\n".as_ptr());
    }

    pub unsafe fn destroy(this: *mut Self) {
        print_str((*this).os, c"\n#include \"src/objects/object-macros-undef.h\"\n".as_ptr());
    }
}

impl ResidueClass {
    /// 2^alignment_log2() is the larget power of 2 that divides all elements of the
    /// congruence class.
    pub unsafe fn alignment_log2(this: *const Self) -> usize {
        if (*this).value == 0 {
            return (*this).modulus_log_2;
        }
        count_trailing_zeros((*this).value) as usize
    }
}

pub unsafe fn print_residue_class(os: *mut basic_ostream, a: *const ResidueClass) -> *mut basic_ostream {
    if ResidueClass::single_value(a).base.base.base.base.base.has_value() {
        return basic_ostream::shl_usize(os, *optional::<usize>::deref_mut_3(&mut ResidueClass::single_value(a)));
    }
    print_str(
        basic_ostream::shl_usize(
            print_str(basic_ostream::shl_usize(print_str(os, c"[".as_ptr()), (*a).value), c" mod 2^".as_ptr()),
            (*a).modulus_log_2,
        ),
        c"]".as_ptr(),
    )
}

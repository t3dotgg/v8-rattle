// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.cc, src/torque/utils.h

use std::marker::PhantomData;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::{any_of_3, find_str, replace, transform};
use crate::lib::ctype::{isdigit, islower, isupper, isxdigit, tolower, toupper};
use crate::lib::deque::deque;
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    CallBuiltinPointerType, __hash_node, __hash_node_destructor, __hash_table, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{IosVtable, ios, ios_base, ios_base_seekdir, streampos};
use crate::lib::iterator::{
    __wrap_iter, back_inserter, begin, distance, end, eq_wrap_iter, istreambuf_iterator, ne_ptr___wrap_iter,
    reverse_iterator,
};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{ConstructAtJsonObject, ConstructAtType, DestroyAt, allocator, unique_ptr_2};
use crate::lib::optional::{Destroy_5, NULLOPT, OptionalStringBasicString, optional_2, optional_3};
use crate::lib::ostream::{OstreamVtable, ostream, print_i8, print_str, print_string, print_u8};
use crate::lib::queue::queue;
use crate::lib::set::SetType;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::{CharTraitsI8, add_str, add_str_copy, add_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_set::{UnorderedSetBlock, unordered_set};
use crate::lib::utility::{__exception_guard_exceptions, pair};
use crate::lib::vector::{
    GenericParameters, TypeVector, VectorConstructTransaction, VectorStringPairString, VectorTypePtr, vector,
    vector_destroy_vector,
};
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableScopeTorqueMessages, ContextualVariableTorqueMessages,
};
use crate::src::base::hashing::{HashValueWithValue, hash};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::{Shl, unreachable};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::torque::types;
use crate::src::torque::ast::{GenericParameter, Identifier, print_identifier};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::transform_type_ptr;
use crate::src::torque::copies::lib::ostream::{OSTREAM_TYPE_INFO, print_string_view};
use crate::src::torque::copies::lib::streambuf::STREAMBUF_TYPE_INFO;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES;
use crate::src::torque::declarable::{
    Callable, CurrentScope, Macro, PrintGenericCallableClosure, QualifiedName, Scope, SpecializationRequester,
    print_qualified_name,
};
use crate::src::torque::instructions::{
    DefinitionLocation, PrintCallCsaMacroAndBranchInstructionClosure, PrintCallIntrinsicInstructionClosure,
};
use crate::src::torque::rust_generator::{EmitBlockWithDeclarationsClosure, WriteFunctionHeadClosure};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, print_source_position};
use crate::src::torque::types::{
    AbstractType, AggregateType, BuiltinPointerType, ClassType, ExtendClosure, Type, print_type,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessage {
    pub message: string,
    pub position: optional_3<SourcePosition>,
    pub kind: TorqueMessageKind,
}

impl TorqueMessage {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { message: string::new(), position: optional_3::new(), kind: TorqueMessageKind::Error }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { message: string::new_move(other.message.p()), position: other.position, kind: other.kind }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { message: string::new_copy(other.message.p()), position: other.position, kind: other.kind }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.message.assign_move(other.message.p());
        self.m().position = other.position;
        self.m().kind = other.kind;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.message.assign_str_str_2(other.message.p());
        self.m().position = other.position;
        self.m().kind = other.kind;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

rt::forward!(TorqueMessage as NewWithZone<Ptr<TorqueMessage>, false, (), (), (), false>: new(other: Ptr<TorqueMessage>) -> Self = Self::new_move);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TorqueMessageKind {
    Error,
    Lint,
}

impl rt::Destroy for TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMessage) { TorqueMessage::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessages {
    pub _empty: u8,
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, t: Ptr<T>) -> Ptr<ostream>;
}

pub unsafe fn to_string_i8<const N: usize>(ret: Ptr<string>, args: Ptr<[i8; N]>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_2!(Use::new::<ostream>(print_str(
        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        args.cast()
    )));
    stream.str(ret);
}

pub unsafe fn to_string_4<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_type_type<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<Type>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_usize(
    ret: Ptr<string>,
    args: Ptr<[i8; 10]>,
    args_2: Ptr<usize>,
    args_3: Ptr<[i8; 19]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 8]>,
    args_6: Ptr<usize>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_2),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type<const N: usize>(ret: Ptr<string>, args: Ptr<[i8; N]>, args_2: Ptr<Type>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())),
        Use::new::<ostream>(rt::ok!(print_type(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args_2
        )))
    );
    stream.str(ret);
}

pub unsafe fn to_string_6<const N: usize>(ret: Ptr<string>, args: Ptr<[i8; N]>, args_2: Ptr<string>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())),
        Use::new::<ostream>(print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args_2))
    );
    stream.str(ret);
}

pub unsafe fn to_string_string_ref_usize(
    ret: Ptr<string>,
    args: Ptr<[i8; 11]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 2]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 3]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 12]>,
    args_8: Ptr<usize>,
    args_9: Ptr<[i8; 10]>,
    args_10: Ptr<i32>,
    args_11: Ptr<[i8; 5]>,
    args_12: Ptr<i32>,
    args_13: Ptr<[i8; 11]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 13] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_8),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_9.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_i32(*args_10),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_11.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_i32(*args_12),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_13.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_type_isize(
    ret: Ptr<string>,
    args: Ptr<[i8; 11]>,
    args_2: Ptr<isize>,
    args_3: Ptr<[i8; 17]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 17]>,
    args_6: Ptr<Type>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_isize(*args_2),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6
            ))),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_string_ref(
    ret: Ptr<string>,
    args: Ptr<[i8; 12]>,
    args_2: Ptr<string>,
    args_3: Ptr<Ptr<i8>>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_3)),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_str<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<Ptr<i8>>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_2)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_qualified_name<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<Ptr<i8>>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<QualifiedName>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_2)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_qualified_name(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_str_usize(
    ret: Ptr<string>,
    args: Ptr<[i8; 13]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 21]>,
    args_4: Ptr<Ptr<i8>>,
    args_5: Ptr<[i8; 2]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 22]>,
    args_8: Ptr<usize>,
    args_9: Ptr<[i8; 58]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_4)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_8),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_9.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_3<const N: usize, const M: usize, T: Copy, const K: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
) where
    ostream: Shl<T>,
{
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(<ostream as Shl<T>>::shl(
                &stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
                *args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_2<const N: usize, const M: usize, const K: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; K]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_string_ref(
    ret: Ptr<string>,
    args: Ptr<[i8; 14]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 14]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 48]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 21]>,
    args_8: Ptr<string>,
    args_9: Ptr<string>,
    args_10: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_8,
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_9,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_10.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_usize_ref<const N: usize, const M: usize, const K: usize, const L: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 6]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; K]>,
    args_8: Ptr<string>,
    args_9: Ptr<[i8; L]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_8,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_9.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_str_i8(
    ret: Ptr<string>,
    args: Ptr<[i8; 14]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<Ptr<i8>>,
    args_5: Ptr<[i8; 33]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_4)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_qualified_name(
    ret: Ptr<string>,
    args: Ptr<[i8; 14]>,
    args_2: Ptr<QualifiedName>,
    args_3: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_qualified_name(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_4<const N: usize, const M: usize, T: Copy>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; 2]>,
) where
    Ptr<ostream>: OpShl<T>,
{
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(<Ptr<ostream> as OpShl<T>>::op_shl(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_type_2<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<Type>,
    args_3: Ptr<[i8; M]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_ref_string<const N: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 14]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 27]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string<const N: usize, const M: usize, const K: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_usize<const N: usize, const M: usize, const K: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<usize>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<usize>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_4),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_identifier<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<Ptr<Identifier>>,
    args_3: Ptr<[i8; M]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_identifier(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_5(
    ret: Ptr<string>,
    args: Ptr<[i8; 18]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 8]>,
    args_4: Ptr<i8>,
    args_5: Ptr<Ptr<Scope>>,
    args_6: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_i8(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_4)),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_void((*args_5).cast()),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_i8(
    ret: Ptr<string>,
    args: Ptr<[i8; 22]>,
    args_2: Ptr<Ptr<i8>>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 43]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_2)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_usize_2<const N: usize, const M: usize, const K: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<usize>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<usize>,
    args_5: Ptr<[i8; K]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_2),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_4),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_source_position_2(
    ret: Ptr<string>,
    args: Ptr<[i8; 24]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 58]>,
    args_4: Ptr<SourcePosition>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_source_position(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_5<const N: usize, T: Copy, U: Copy>(ret: Ptr<string>, args: Ptr<[i8; N]>, args_2: Ptr<T>)
where
    Ptr<ostream>: OpShl<U>,
{
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())),
        Use::new::<ostream>(rt::ok!(<Ptr<ostream> as OpShl<U>>::op_shl(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args_2.cast()
        )))
    );
    stream.str(ret);
}

pub unsafe fn to_string_string_string(
    ret: Ptr<string>,
    args: Ptr<[i8; 25]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 6]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 11]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 27]>,
    args_8: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_8,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_vector(
    ret: Ptr<string>,
    args: Ptr<[i8; 27]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 14]>,
    args_4: Ptr<TypeVector>,
    args_5: Ptr<[i8; 15]>,
    args_6: Ptr<SourcePosition>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(types::print_type_vector(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_source_position(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_6,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_i32(
    ret: Ptr<string>,
    args: Ptr<[i8; 32]>,
    args_2: Ptr<i32>,
    args_3: Ptr<[i8; 5]>,
    args_4: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_i32(*args_2),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_i8_type(
    ret: Ptr<string>,
    args: Ptr<[i8; 36]>,
    args_2: Ptr<Type>,
    args_3: Ptr<[i8; 29]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_aggregate_type(
    ret: Ptr<string>,
    args: Ptr<[i8; 37]>,
    args_2: Ptr<AggregateType>,
    args_3: Ptr<[i8; 20]>,
    args_4: Ptr<Type>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast()
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_builtin_pointer_type(
    ret: Ptr<string>,
    args: Ptr<[i8; 39]>,
    args_2: Ptr<BuiltinPointerType>,
    args_3: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast()
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_identifier(
    ret: Ptr<string>,
    args: Ptr<[i8; 43]>,
    args_2: Ptr<Ptr<Identifier>>,
    args_3: Ptr<[i8; 18]>,
    args_4: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_identifier(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_usize(
    ret: Ptr<string>,
    args: Ptr<[i8; 45]>,
    args_2: Ptr<Type>,
    args_3: Ptr<[i8; 21]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 16]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_identifier(ret: Ptr<string>, args: Ptr<[i8; 46]>, args_2: Ptr<Ptr<Identifier>>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())),
        Use::new::<ostream>(print_identifier(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            *args_2
        ))
    );
    stream.str(ret);
}

pub unsafe fn to_string_type_i8_identifier(
    ret: Ptr<string>,
    args: Ptr<[i8; 59]>,
    args_2: Ptr<Ptr<Identifier>>,
    args_3: Ptr<[i8; 11]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_identifier(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_vector_list_print_adaptor(
    ret: Ptr<string>,
    args: Ptr<[i8; 64]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 15]>,
    args_4: Ptr<ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>>,
    args_5: Ptr<[i8; 17]>,
    args_6: Ptr<Type>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type_vector_3(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6
            ))),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_7<const N: usize>(ret: Ptr<string>, args: Ptr<[i8; N]>, args_2: Ptr<usize>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())),
        Use::new::<ostream>(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_2)
        )
    );
    stream.str(ret);
}

pub unsafe fn to_string_usize_ref_ref<const N: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 13]>,
    args_4: Ptr<usize>,
    args_5: Ptr<[i8; 10]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 11]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_4),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_3<const N: usize, const M: usize, T: Copy, const K: usize, const L: usize>(
    ret: Ptr<string>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<T>,
    args_7: Ptr<[i8; L]>,
) where
    ostream: Shl<T>,
{
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(<ostream as Shl<T>>::shl(
                &stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
                *args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(<ostream as Shl<T>>::shl(
                &stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>(),
                *args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_residue_class(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 12]>,
    args_4: Ptr<ResidueClass>,
    args_5: Ptr<[i8; 9]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 15]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_residue_class(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_usize_ref(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 17]>,
    args_4: Ptr<usize>,
    args_5: Ptr<[i8; 5]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 19]>,
    args_8: Ptr<string>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_4),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_8,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_str_string(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 21]>,
    args_4: Ptr<Ptr<i8>>,
    args_5: Ptr<[i8; 9]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 11]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_4)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_2_string_views(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 22]>,
    args_4: Ptr<string_view>,
    args_5: Ptr<[i8; 10]>,
    args_6: Ptr<string_view>,
    args_7: Ptr<[i8; 11]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string_view(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_string_view(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_str_str(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<Ptr<i8>>,
    args_5: Ptr<[i8; 10]>,
    args_6: Ptr<Ptr<i8>>,
    args_7: Ptr<[i8; 11]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_4)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_6)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_string_view_type(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<string_view>,
    args_5: Ptr<[i8; 38]>,
    args_6: Ptr<Type>,
    args_7: Ptr<[i8; 5]>,
    args_8: Ptr<string_view>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(print_string_view(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(print_string_view(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_8,
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_vector_ref(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 57]>,
    args_4: Ptr<TypeVector>,
    args_5: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(types::print_type_vector(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_usize_string(
    ret: Ptr<string>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 65]>,
    args_4: Ptr<usize>,
    args_5: Ptr<[i8; 5]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 13]>,
    args_8: Ptr<usize>,
    args_9: Ptr<[i8; 5]>,
    args_10: Ptr<usize>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_4),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_6),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_8),
            ),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_9.cast(),
            )),
            Use::new::<ostream>(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args_10),
            ),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_type_identifier(
    ret: Ptr<string>,
    args: Ptr<[i8; 9]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 60]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 15]>,
    args_6: Ptr<Ptr<Identifier>>,
    args_7: Ptr<[i8; 176]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3.cast(),
            )),
            Use::new::<ostream>(rt::ok!(print_type(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4
            ))),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5.cast(),
            )),
            Use::new::<ostream>(print_identifier(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                *args_6,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_str(
    ret: Ptr<string>,
    args: Ptr<Ptr<i8>>,
    args_2: Ptr<[i8; 37]>,
    args_3: Ptr<Ptr<i8>>,
    args_4: Ptr<[i8; 12]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast(),
            )),
            Use::new::<ostream>(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *args_3)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_string<const N: usize, const M: usize>(
    ret: Ptr<string>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 3]>,
    args_3: Ptr<string>,
    args_4: Ptr<[i8; N]>,
    args_5: Ptr<string>,
    args_6: Ptr<[i8; M]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string(ret: Ptr<string>, args: Ptr<usize>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_2!(Use::new::<ostream>(
        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_usize(*args)
    ));
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_class_type(ret: Ptr<string>, args: Ptr<ClassType>, args_2: Ptr<[i8; 54]>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(rt::ok!(print_type(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args.cast()
        ))),
        Use::new::<ostream>(print_str(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args_2.cast()
        ))
    );
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_type(ret: Ptr<string>, args: Ptr<Type>, args_2: Ptr<[i8; 55]>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_!(
        Use::new::<ostream>(rt::ok!(print_type(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args
        ))),
        Use::new::<ostream>(print_str(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            args_2.cast()
        ))
    );
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_string_string(
    ret: Ptr<string>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 3]>,
    args_3: Ptr<string>,
    args_4: Ptr<[i8; 35]>,
    args_5: Ptr<string>,
    args_6: Ptr<[i8; 45]>,
    args_7: Ptr<string>,
    args_8: Ptr<[i8; 2]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_5,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_6.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_7,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_8.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_2(ret: Ptr<string>, args: Ptr<string>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_2!(Use::new::<ostream>(print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args)));
    stream.str(ret);
}

pub unsafe fn to_string_i8_array_string_move<const N: usize>(
    ret: Ptr<string>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 2]>,
    args_3: Ptr<string>,
    args_4: Ptr<[i8; N]>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(print_string(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args)),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_2.cast(),
            )),
            Use::new::<ostream>(print_string(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_3,
            )),
            Use::new::<ostream>(print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                args_4.cast(),
            )),
        ];
    }
    stream.str(ret);
}

pub unsafe fn to_string_source_position(ret: Ptr<string>, args: Ptr<SourcePosition>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    use_2!(Use::new::<ostream>(print_source_position(
        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        *args
    )));
    stream.str(ret);
}

impl<const N: usize> ToString<[i8; N], Ptr<[i8; N]>> for Ptr<string> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>) { to_string_i8::<N>(ret, args) }
}

impl<const N: usize, const M: usize, T: Copy>
    ToStringWith3Args<[i8; N], string, [i8; M], string, Ptr<[i8; N]>, Ptr<string>, Ptr<[i8; M]>, T> for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Self, args_3: Ptr<[i8; M]>, args_4: Self) {
        to_string_4::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl<const N: usize, const M: usize> ToStringWith3ArgsType<N, Type, M, Ptr<[i8; N]>, Ptr<Type>, Ptr<[i8; M]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<Type>, args_3: Ptr<[i8; M]>, args_4: Ptr<Type>) {
        to_string_type_type_type::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

rt::forward!(Ptr<string> as ToStringWith5Args<[i8; 10], usize, [i8; 19], string, [i8; 8], usize, Ptr<[i8; 10]>, Ptr<usize>, Ptr<[i8; 19]>, Ptr<string>, Ptr<[i8; 8]>, usize>: to_string(ret: Self, args: Ptr<[i8; 10]>, args_2: Ptr<usize>, args_3: Ptr<[i8; 19]>, args_4: Self, args_5: Ptr<[i8; 8]>, args_6: Ptr<usize>) = to_string_string_usize);

impl<const N: usize> ToStringWithArgs<[i8; N], Type, Ptr<[i8; N]>, Ptr<Type>> for Ptr<string> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<Type>) { to_string_type::<N>(ret, args, args_2) }
}

impl<const N: usize, T: Copy> ToStringWithArgsString<N, string, Ptr<[i8; N]>, T> for Ptr<string> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Self) { to_string_6::<N>(ret, args, args_2) }
}

rt::forward!(Ptr<string> as ToStringWith5ArgsIsize<11, isize, 17, Type, 17, Type, Ptr<[i8; 11]>, Ptr<isize>, Ptr<[i8; 17]>, Ptr<Type>, Ptr<[i8; 17]>, Ptr<Type>>: to_string(ret: Self, args: Ptr<[i8; 11]>, args_2: Ptr<isize>, args_3: Ptr<[i8; 17]>, args_4: Ptr<Type>, args_5: Ptr<[i8; 17]>, args_6: Ptr<Type>) = to_string_type_type_isize);

impl<const N: usize, const M: usize, T: Copy> ToStringWith2Args<N, string, [i8; M], Ptr<[i8; N]>, T, Ptr<[i8; M]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Self, args_3: Ptr<[i8; M]>) {
        to_string_i8_array::<N, M>(ret, args, args_2, args_3)
    }
}

rt::forward!(Ptr<string> as ToStringWith2Args<12, string, Ptr<i8>, Ptr<[i8; 12]>, Ptr<string>, Ptr<Ptr<i8>>>: to_string(ret: Self, args: Ptr<[i8; 12]>, args_2: Self, args_3: Ptr<Ptr<i8>>) = to_string_i8_array_string_ref);

impl<const N: usize, const M: usize>
    ToStringWith3Args<[i8; N], Ptr<i8>, [i8; M], string, Ptr<[i8; N]>, Ptr<Ptr<i8>>, Ptr<[i8; M]>, Ptr<string>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<Ptr<i8>>, args_3: Ptr<[i8; M]>, args_4: Self) {
        to_string_string_str::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

impl<const N: usize, const M: usize>
    ToStringWith3Args<
        [i8; N],
        Ptr<i8>,
        [i8; M],
        QualifiedName,
        Ptr<[i8; N]>,
        Ptr<Ptr<i8>>,
        Ptr<[i8; M]>,
        Ptr<QualifiedName>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Ptr<Ptr<i8>>,
        args_3: Ptr<[i8; M]>,
        args_4: Ptr<QualifiedName>,
    ) {
        to_string_qualified_name::<N, M>(ret, args, args_2, args_3, args_4)
    }
}

rt::forward!(Ptr<string> as ToStringWith8Args<13, 21, Ptr<i8>, 2, 22, usize, 58, Ptr<[i8; 13]>, Ptr<[i8; 21]>, Ptr<Ptr<i8>>, Ptr<[i8; 2]>, Ptr<[i8; 22]>, Ptr<usize>, Ptr<[i8; 58]>>: to_string(ret: Self, args: Ptr<[i8; 13]>, args_2: Self, args_3: Ptr<[i8; 21]>, args_4: Ptr<Ptr<i8>>, args_5: Ptr<[i8; 2]>, args_6: Ptr<usize>, args_7: Ptr<[i8; 22]>, args_8: Ptr<usize>, args_9: Ptr<[i8; 58]>) = to_string_str_usize);

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToStringWith4Args<N, string, M, string, K, Ptr<[i8; N]>, Ptr<string>, Ptr<[i8; M]>, T, Ptr<[i8; K]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Self,
        args_5: Ptr<[i8; K]>,
    ) {
        to_string_i8_2::<N, M, K>(ret, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Ptr<string> as ToStringWith9Args<14, 14, string, 48, 21, string, [i8; 2], Ptr<[i8; 14]>, Ptr<[i8; 14]>, Ptr<string>, Ptr<[i8; 48]>, Ptr<string>, Ptr<[i8; 21]>, string, Ptr<string>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 14]>, args_2: Self, args_3: Ptr<[i8; 14]>, args_4: Self, args_5: Ptr<[i8; 48]>, args_6: Self, args_7: Ptr<[i8; 21]>, args_8: Self, args_9: Self, args_10: Ptr<[i8; 2]>) = to_string_string_string_ref);

impl<const N: usize, const M: usize, const K: usize, const L: usize, T: Copy>
    ToStringWith8Args<
        N,
        M,
        string,
        6,
        K,
        string,
        L,
        Ptr<[i8; N]>,
        Ptr<[i8; M]>,
        Ptr<string>,
        Ptr<[i8; 6]>,
        Ptr<[i8; K]>,
        T,
        Ptr<[i8; L]>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Self,
        args_5: Ptr<[i8; 6]>,
        args_6: Ptr<usize>,
        args_7: Ptr<[i8; K]>,
        args_8: Self,
        args_9: Ptr<[i8; L]>,
    ) {
        to_string_string_usize_ref::<N, M, K, L>(
            ret, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

rt::forward!(Ptr<string> as ToStringWith4Args<14, string, 3, Ptr<i8>, 33, Ptr<[i8; 14]>, Ptr<string>, Ptr<[i8; 3]>, Ptr<i8>, Ptr<[i8; 33]>>: to_string(ret: Self, args: Ptr<[i8; 14]>, args_2: Self, args_3: Ptr<[i8; 3]>, args_4: Ptr<Ptr<i8>>, args_5: Ptr<[i8; 33]>) = to_string_str_i8);
rt::forward!(Ptr<string> as ToStringWith2Args<14, QualifiedName, [i8; 2], Ptr<[i8; 14]>, Ptr<QualifiedName>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 14]>, args_2: Ptr<QualifiedName>, args_3: Ptr<[i8; 2]>) = to_string_i8_array_qualified_name);

impl<const N: usize, const M: usize, T: Copy>
    ToStringWith4ArgsMut<N, string, M, T, Ptr<[i8; N]>, Ptr<string>, Ptr<[i8; M]>, Ptr<T>> for Ptr<string>
where
    Ptr<ostream>: OpShl<T>,
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Ptr<T>,
        args_5: Ptr<[i8; 2]>,
    ) {
        to_string_i8_4::<N, M, T>(ret, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize, const M: usize> ToStringWith2ArgsType<N, Type, M, Ptr<[i8; N]>, Ptr<Type>, Ptr<[i8; M]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<Type>, args_3: Ptr<[i8; M]>) {
        to_string_i8_array_type_2::<N, M>(ret, args, args_2, args_3)
    }
}

impl<const N: usize>
    ToStringWith6Args<
        N,
        14,
        string,
        27,
        string,
        2,
        Ptr<[i8; N]>,
        Ptr<[i8; 14]>,
        Ptr<string>,
        Ptr<[i8; 27]>,
        Ptr<string>,
        Ptr<[i8; 2]>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; 14]>,
        args_4: Self,
        args_5: Ptr<[i8; 27]>,
        args_6: Self,
        args_7: Ptr<[i8; 2]>,
    ) {
        to_string_string_ref_string::<N>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToStringWith5Args<
        [i8; N],
        string,
        [i8; M],
        string,
        [i8; K],
        string,
        Ptr<[i8; N]>,
        Ptr<string>,
        Ptr<[i8; M]>,
        T,
        Ptr<[i8; K]>,
        T,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Self,
        args_5: Ptr<[i8; K]>,
        args_6: Self,
    ) {
        to_string_string::<N, M, K>(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToStringWith5Args<
        [i8; N],
        string,
        [i8; M],
        usize,
        [i8; K],
        usize,
        Ptr<[i8; N]>,
        Ptr<string>,
        Ptr<[i8; M]>,
        T,
        Ptr<[i8; K]>,
        usize,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Ptr<usize>,
        args_5: Ptr<[i8; K]>,
        args_6: Ptr<usize>,
    ) {
        to_string_usize::<N, M, K>(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<const N: usize, const M: usize>
    ToStringWith2Args<N, Ptr<Identifier>, [i8; M], Ptr<[i8; N]>, Ptr<Ptr<Identifier>>, Ptr<[i8; M]>> for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<Ptr<Identifier>>, args_3: Ptr<[i8; M]>) {
        to_string_i8_array_identifier::<N, M>(ret, args, args_2, args_3)
    }
}

rt::forward!(Ptr<string> as ToStringWith5Args<[i8; 18], string, [i8; 8], i8, Ptr<Scope>, [i8; 2], Ptr<[i8; 18]>, Ptr<string>, Ptr<[i8; 8]>, Ptr<i8>, Ptr<Ptr<Scope>>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 18]>, args_2: Self, args_3: Ptr<[i8; 8]>, args_4: Ptr<i8>, args_5: Ptr<Ptr<Scope>>, args_6: Ptr<[i8; 2]>) = to_string_i8_5);
rt::forward!(Ptr<string> as ToStringWith4Args<22, Ptr<i8>, 3, string, 43, Ptr<[i8; 22]>, Ptr<Ptr<i8>>, Ptr<[i8; 3]>, Ptr<string>, Ptr<[i8; 43]>>: to_string(ret: Self, args: Ptr<[i8; 22]>, args_2: Ptr<Ptr<i8>>, args_3: Ptr<[i8; 3]>, args_4: Self, args_5: Ptr<[i8; 43]>) = to_string_string_i8);

impl<const N: usize, const M: usize, const K: usize, T: Copy>
    ToStringWith4Args<N, usize, M, usize, K, Ptr<[i8; N]>, T, Ptr<[i8; M]>, usize, Ptr<[i8; K]>> for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Ptr<usize>,
        args_3: Ptr<[i8; M]>,
        args_4: Ptr<usize>,
        args_5: Ptr<[i8; K]>,
    ) {
        to_string_usize_2::<N, M, K>(ret, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Ptr<string> as ToStringWith3Args<[i8; 24], string, [i8; 58], SourcePosition, Ptr<[i8; 24]>, Ptr<string>, Ptr<[i8; 58]>, SourcePosition>: to_string(ret: Self, args: Ptr<[i8; 24]>, args_2: Self, args_3: Ptr<[i8; 58]>, args_4: Ptr<SourcePosition>) = to_string_source_position_2);
rt::forward!(Ptr<string> as ToStringWithArgs<[i8; 25], Macro, Ptr<[i8; 25]>, Ptr<Macro>>: to_string(ret: Self, args: Ptr<[i8; 25]>, args_2: Ptr<Macro>) = to_string_5::<25, Macro, Callable>);
rt::forward!(Ptr<string> as ToStringWithArgs<[i8; 49], AbstractType, Ptr<[i8; 49]>, Ptr<AbstractType>>: to_string(ret: Self, args: Ptr<[i8; 49]>, args_2: Ptr<AbstractType>) = to_string_5::<49, AbstractType, Type>);
rt::forward!(Ptr<string> as ToStringWith7Args<[i8; 25], string, [i8; 6], string, [i8; 11], string, [i8; 27], string, Ptr<[i8; 25]>, Ptr<string>, Ptr<[i8; 6]>, Ptr<string>, Ptr<[i8; 11]>, Ptr<string>, Ptr<[i8; 27]>, Ptr<string>>: to_string(ret: Self, args: Ptr<[i8; 25]>, args_2: Self, args_3: Ptr<[i8; 6]>, args_4: Self, args_5: Ptr<[i8; 11]>, args_6: Self, args_7: Ptr<[i8; 27]>, args_8: Self) = to_string_string_string);
rt::forward!(Ptr<string> as ToStringWith5ArgsIsize<27, string, 14, TypeVector, 15, SourcePosition, Ptr<[i8; 27]>, Ptr<string>, Ptr<[i8; 14]>, Ptr<TypeVector>, Ptr<[i8; 15]>, SourcePosition>: to_string(ret: Self, args: Ptr<[i8; 27]>, args_2: Self, args_3: Ptr<[i8; 14]>, args_4: Ptr<TypeVector>, args_5: Ptr<[i8; 15]>, args_6: Ptr<SourcePosition>) = to_string_type_vector);
rt::forward!(Ptr<string> as ToStringWith3Args<[i8; 32], i32, [i8; 5], string, Ptr<[i8; 32]>, Ptr<i32>, Ptr<[i8; 5]>, Ptr<string>>: to_string(ret: Self, args: Ptr<[i8; 32]>, args_2: Ptr<i32>, args_3: Ptr<[i8; 5]>, args_4: Self) = to_string_string_i32);
rt::forward!(Ptr<string> as ToStringWith4ArgsMut<36, Type, 29, Type, Ptr<[i8; 36]>, Ptr<Type>, Ptr<[i8; 29]>, Ptr<Type>>: to_string(ret: Self, args: Ptr<[i8; 36]>, args_2: Ptr<Type>, args_3: Ptr<[i8; 29]>, args_4: Ptr<Type>, args_5: Ptr<[i8; 2]>) = to_string_type_i8_type);
rt::forward!(Ptr<string> as ToStringWith3ArgsType<37, AggregateType, 20, Ptr<[i8; 37]>, Ptr<AggregateType>, Ptr<[i8; 20]>>: to_string(ret: Self, args: Ptr<[i8; 37]>, args_2: Ptr<AggregateType>, args_3: Ptr<[i8; 20]>, args_4: Ptr<Type>) = to_string_type_aggregate_type);
rt::forward!(Ptr<string> as ToStringWith2ArgsType<39, BuiltinPointerType, 2, Ptr<[i8; 39]>, Ptr<BuiltinPointerType>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 39]>, args_2: Ptr<BuiltinPointerType>, args_3: Ptr<[i8; 2]>) = to_string_i8_array_builtin_pointer_type);
rt::forward!(Ptr<string> as ToStringWith3Args<[i8; 43], Ptr<Identifier>, [i8; 18], string, Ptr<[i8; 43]>, Ptr<Ptr<Identifier>>, Ptr<[i8; 18]>, Ptr<string>>: to_string(ret: Self, args: Ptr<[i8; 43]>, args_2: Ptr<Ptr<Identifier>>, args_3: Ptr<[i8; 18]>, args_4: Self) = to_string_string_identifier);
rt::forward!(Ptr<string> as ToStringWith6ArgsType<45, Type, 21, 16, usize, 2, Ptr<[i8; 45]>, Ptr<Type>, Ptr<[i8; 21]>, Ptr<[i8; 16]>, usize, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 45]>, args_2: Ptr<Type>, args_3: Ptr<[i8; 21]>, args_4: Ptr<Type>, args_5: Ptr<[i8; 16]>, args_6: Ptr<usize>, args_7: Ptr<[i8; 2]>) = to_string_type_usize);
rt::forward!(Ptr<string> as ToStringWithArgsString<46, Ptr<Identifier>, Ptr<[i8; 46]>, Ptr<Ptr<Identifier>>>: to_string(ret: Self, args: Ptr<[i8; 46]>, args_2: Ptr<Ptr<Identifier>>) = to_string_identifier);
rt::forward!(Ptr<string> as ToStringWith4ArgsMut<59, Ptr<Identifier>, 11, Type, Ptr<[i8; 59]>, Ptr<Ptr<Identifier>>, Ptr<[i8; 11]>, Ptr<Type>>: to_string(ret: Self, args: Ptr<[i8; 59]>, args_2: Ptr<Ptr<Identifier>>, args_3: Ptr<[i8; 11]>, args_4: Ptr<Type>, args_5: Ptr<[i8; 2]>) = to_string_type_i8_identifier);
rt::forward!(Ptr<string> as ToStringWith5ArgsIsize<64, string, 15, ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>, 17, Type, Ptr<[i8; 64]>, Ptr<string>, Ptr<[i8; 15]>, ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>, Ptr<[i8; 17]>, Ptr<Type>>: to_string(ret: Self, args: Ptr<[i8; 64]>, args_2: Self, args_3: Ptr<[i8; 15]>, args_4: Ptr<ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>>, args_5: Ptr<[i8; 17]>, args_6: Ptr<Type>) = to_string_type_vector_list_print_adaptor);

impl<const N: usize, T: Copy> ToStringWithArgsString<N, usize, Ptr<[i8; N]>, T> for Ptr<string> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Ptr<[i8; N]>, args_2: Ptr<usize>) { to_string_7::<N>(ret, args, args_2) }
}

impl<const N: usize>
    ToStringWith6Args<
        N,
        13,
        usize,
        10,
        string,
        11,
        Ptr<[i8; N]>,
        Ptr<[i8; 13]>,
        Ptr<usize>,
        Ptr<[i8; 10]>,
        string,
        Ptr<[i8; 11]>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; 13]>,
        args_4: Ptr<usize>,
        args_5: Ptr<[i8; 10]>,
        args_6: Self,
        args_7: Ptr<[i8; 11]>,
    ) {
        to_string_usize_ref_ref::<N>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<const N: usize, const M: usize>
    ToStringWith6Args<
        N,
        M,
        usize,
        10,
        usize,
        11,
        Ptr<[i8; N]>,
        Ptr<[i8; M]>,
        Ptr<usize>,
        Ptr<[i8; 10]>,
        Ptr<usize>,
        Ptr<[i8; 11]>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; N]>,
        args_2: Self,
        args_3: Ptr<[i8; M]>,
        args_4: Ptr<usize>,
        args_5: Ptr<[i8; 10]>,
        args_6: Ptr<usize>,
        args_7: Ptr<[i8; 11]>,
    ) {
        to_string_3::<N, M, usize, 10, 11>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

rt::forward!(Ptr<string> as ToStringWith6Args<7, 18, usize, 50, usize, 10, Ptr<[i8; 7]>, Ptr<[i8; 18]>, usize, Ptr<[i8; 50]>, usize, Ptr<[i8; 10]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 18]>, args_4: Ptr<usize>, args_5: Ptr<[i8; 50]>, args_6: Ptr<usize>, args_7: Ptr<[i8; 10]>) = to_string_3::<7, 18, usize, 50, 10>);
rt::forward!(Ptr<string> as ToStringWith6Args<7, 43, bool, 15, bool, 2, Ptr<[i8; 7]>, Ptr<[i8; 43]>, Ptr<bool>, Ptr<[i8; 15]>, Ptr<bool>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 43]>, args_4: Ptr<bool>, args_5: Ptr<[i8; 15]>, args_6: Ptr<bool>, args_7: Ptr<[i8; 2]>) = to_string_3::<7, 43, bool, 15, 2>);

impl<const N: usize, const M: usize, T: Copy>
    ToStringWith6Args<7, N, usize, 18, usize, M, Ptr<[i8; 7]>, Ptr<[i8; N]>, Ptr<usize>, Ptr<[i8; 18]>, T, Ptr<[i8; M]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Ptr<[i8; 7]>,
        args_2: Self,
        args_3: Ptr<[i8; N]>,
        args_4: Ptr<usize>,
        args_5: Ptr<[i8; 18]>,
        args_6: Ptr<usize>,
        args_7: Ptr<[i8; M]>,
    ) {
        to_string_3::<7, N, usize, 18, M>(ret, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

rt::forward!(Ptr<string> as ToStringWith6Args<7, 12, ResidueClass, 9, usize, 15, Ptr<[i8; 7]>, Ptr<[i8; 12]>, Ptr<ResidueClass>, Ptr<[i8; 9]>, usize, Ptr<[i8; 15]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 12]>, args_4: Ptr<ResidueClass>, args_5: Ptr<[i8; 9]>, args_6: Ptr<usize>, args_7: Ptr<[i8; 15]>) = to_string_residue_class);
rt::forward!(Ptr<string> as ToStringWith7Args<[i8; 7], string, [i8; 17], usize, [i8; 5], string, [i8; 19], string, Ptr<[i8; 7]>, Ptr<string>, Ptr<[i8; 17]>, Ptr<usize>, Ptr<[i8; 5]>, Ptr<string>, Ptr<[i8; 19]>, Ptr<string>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 17]>, args_4: Ptr<usize>, args_5: Ptr<[i8; 5]>, args_6: Self, args_7: Ptr<[i8; 19]>, args_8: Self) = to_string_usize_ref);
rt::forward!(Ptr<string> as ToStringWith6Args<7, 21, Ptr<i8>, 9, string, 11, Ptr<[i8; 7]>, Ptr<[i8; 21]>, Ptr<i8>, Ptr<[i8; 9]>, string, Ptr<[i8; 11]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 21]>, args_4: Ptr<Ptr<i8>>, args_5: Ptr<[i8; 9]>, args_6: Self, args_7: Ptr<[i8; 11]>) = to_string_str_string);
rt::forward!(Ptr<string> as ToStringWith6Args<7, 22, string_view, 10, string_view, 11, Ptr<[i8; 7]>, Ptr<[i8; 22]>, string_view, Ptr<[i8; 10]>, string_view, Ptr<[i8; 11]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 22]>, args_4: Ptr<string_view>, args_5: Ptr<[i8; 10]>, args_6: Ptr<string_view>, args_7: Ptr<[i8; 11]>) = to_string_2_string_views);
rt::forward!(Ptr<string> as ToStringWith6Args<7, 3, Ptr<i8>, 10, Ptr<i8>, 11, Ptr<[i8; 7]>, Ptr<[i8; 3]>, Ptr<i8>, Ptr<[i8; 10]>, Ptr<i8>, Ptr<[i8; 11]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 3]>, args_4: Ptr<Ptr<i8>>, args_5: Ptr<[i8; 10]>, args_6: Ptr<Ptr<i8>>, args_7: Ptr<[i8; 11]>) = to_string_str_str);
rt::forward!(Ptr<string> as ToStringWith4Args<7, string, 57, TypeVector, 2, Ptr<[i8; 7]>, Ptr<string>, Ptr<[i8; 57]>, Ptr<TypeVector>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 57]>, args_4: Ptr<TypeVector>, args_5: Ptr<[i8; 2]>) = to_string_type_vector_ref);
rt::forward!(Ptr<string> as ToStringWith9Args<7, 65, usize, 5, 13, [i8; 5], usize, Ptr<[i8; 7]>, Ptr<[i8; 65]>, usize, Ptr<[i8; 5]>, Ptr<usize>, Ptr<[i8; 13]>, Ptr<usize>, Ptr<[i8; 5]>, usize>: to_string(ret: Self, args: Ptr<[i8; 7]>, args_2: Self, args_3: Ptr<[i8; 65]>, args_4: Ptr<usize>, args_5: Ptr<[i8; 5]>, args_6: Ptr<usize>, args_7: Ptr<[i8; 13]>, args_8: Ptr<usize>, args_9: Ptr<[i8; 5]>, args_10: Ptr<usize>) = to_string_usize_string);
rt::forward!(Ptr<string> as ToStringWith6ArgsType<9, string, 60, 15, Ptr<Identifier>, 176, Ptr<[i8; 9]>, Ptr<string>, Ptr<[i8; 60]>, Ptr<[i8; 15]>, Ptr<Ptr<Identifier>>, Ptr<[i8; 176]>>: to_string(ret: Self, args: Ptr<[i8; 9]>, args_2: Self, args_3: Ptr<[i8; 60]>, args_4: Ptr<Type>, args_5: Ptr<[i8; 15]>, args_6: Ptr<Ptr<Identifier>>, args_7: Ptr<[i8; 176]>) = to_string_type_identifier);
rt::forward!(Ptr<string> as ToStringWith3Args<Ptr<i8>, [i8; 37], Ptr<i8>, [i8; 12], Ptr<Ptr<i8>>, Ptr<[i8; 37]>, Ptr<Ptr<i8>>, Ptr<[i8; 12]>>: to_string(ret: Self, args: Ptr<Ptr<i8>>, args_2: Ptr<[i8; 37]>, args_3: Ptr<Ptr<i8>>, args_4: Ptr<[i8; 12]>) = to_string_i8_array_str);

impl<const N: usize, const M: usize>
    ToStringWith5Args<
        string,
        [i8; 3],
        string,
        [i8; N],
        string,
        [i8; M],
        Ptr<string>,
        Ptr<[i8; 3]>,
        Ptr<string>,
        Ptr<[i8; N]>,
        Ptr<string>,
        Ptr<[i8; M]>,
    > for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(
        ret: Self,
        args: Self,
        args_2: Ptr<[i8; 3]>,
        args_3: Self,
        args_4: Ptr<[i8; N]>,
        args_5: Self,
        args_6: Ptr<[i8; M]>,
    ) {
        to_string_i8_array_string::<N, M>(ret, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(Ptr<string> as ToStringWithArgs<ClassType, [i8; 54], Ptr<ClassType>, Ptr<[i8; 54]>>: to_string(ret: Self, args: Ptr<ClassType>, args_2: Ptr<[i8; 54]>) = to_string_i8_array_class_type);
rt::forward!(Ptr<string> as ToStringWithArgs<Type, [i8; 55], Ptr<Type>, Ptr<[i8; 55]>>: to_string(ret: Self, args: Ptr<Type>, args_2: Ptr<[i8; 55]>) = to_string_i8_array_type);
rt::forward!(Ptr<string> as ToStringWith7Args<string, [i8; 3], string, [i8; 35], string, [i8; 45], string, [i8; 2], Ptr<string>, Ptr<[i8; 3]>, Ptr<string>, Ptr<[i8; 35]>, Ptr<string>, Ptr<[i8; 45]>, Ptr<string>, Ptr<[i8; 2]>>: to_string(ret: Self, args: Self, args_2: Ptr<[i8; 3]>, args_3: Self, args_4: Ptr<[i8; 35]>, args_5: Self, args_6: Ptr<[i8; 45]>, args_7: Self, args_8: Ptr<[i8; 2]>) = to_string_i8_array_string_string);

impl<T: Copy> ToString<string, T> for Ptr<string> {
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Self) { to_string_2(ret, args) }
}

impl<const N: usize>
    ToStringWith3Args<string, [i8; 2], string, [i8; N], string, Ptr<[i8; 2]>, Ptr<string>, Ptr<[i8; N]>>
    for Ptr<string>
{
    #[inline(always)]
    unsafe fn to_string(ret: Self, args: Self, args_2: Ptr<[i8; 2]>, args_3: Self, args_4: Ptr<[i8; N]>) {
        to_string_i8_array_string_move::<N>(ret, args, args_2, args_3, args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageBuilder {
    pub message: TorqueMessage,
    pub extra_messages: vector<TorqueMessage, allocator<TorqueMessage>>,
}

impl MessageBuilder {
    #[inline]
    pub unsafe fn position(&self, mut position: SourcePosition) -> Ptr<Self> {
        self.message.position.assign_value_source_position(position.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // This will also get called in case the error is thrown.
        self.report();
        self.extra_messages.destroy_4();
        self.message.destroy();
    }
}

impl rt::Destroy for MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MessageBuilder) {
        let _hidden = rt::hide_thrown();
        MessageBuilder::destroy(&*this)
    }
}

/// Used for throwing exceptions. Retrieve TorqueMessage from the contextual
/// for specific error information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueAbortCompilation {
    pub _empty: u8,
}

pub trait ToString<T, Args0>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Ptr<T>);
}

pub trait ToStringWith3Args<T, U, V, W, Args0, Args1, Args2, Args3>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Ptr<T>, args_2: Args1, args_3: Args2, args_4: Ptr<W>);
}

pub trait ToStringWith3ArgsType<const N: usize, T, const M: usize, Args0, Args1, Args2>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Args1, args_3: Args2, args_4: Ptr<Type>);
}

pub trait ToStringWith5Args<T, U, V, W, X, Y, Args0, Args1, Args2, Args3, Args4, Args5>: Sized {
    unsafe fn to_string(
        ret: Ptr<string>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Ptr<W>,
        args_5: Args4,
        args_6: Ptr<Y>,
    );
}

pub trait ToStringWithArgs<T, U, Args0, Args1>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Args1);
}

pub trait ToStringWithArgsString<const N: usize, T, Args0, Args1>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Ptr<T>);
}

pub trait ToStringWith5ArgsIsize<
    const N: usize,
    T,
    const M: usize,
    U,
    const K: usize,
    V,
    Args0,
    Args1,
    Args2,
    Args3,
    Args4,
    Args5,
>: Sized
{
    unsafe fn to_string(
        ret: Ptr<string>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Ptr<U>,
        args_5: Args4,
        args_6: Ptr<V>,
    );
}

pub trait ToStringWith2Args<const N: usize, T, U, Args0, Args1, Args2>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Ptr<T>, args_3: Args2);
}

pub trait ToStringWith8Args<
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
        ret: Ptr<string>,
        args: Args0,
        args_2: Ptr<string>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Ptr<usize>,
        args_7: Args6,
        args_8: Ptr<U>,
        args_9: Args8,
    );
}

pub trait ToStringWith4Args<const N: usize, T, const M: usize, U, const K: usize, Args0, Args1, Args2, Args3, Args4>:
    Sized
{
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Ptr<T>, args_3: Args2, args_4: Ptr<U>, args_5: Args4);
}

pub trait ToStringWith9Args<
    const N: usize,
    const M: usize,
    T,
    const K: usize,
    const L: usize,
    U,
    V,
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
        ret: Ptr<string>,
        args: Args0,
        args_2: Ptr<string>,
        args_3: Args2,
        args_4: Args5,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args5,
        args_9: Args8,
        args_10: Ptr<V>,
    );
}

pub trait ToStringWith4ArgsMut<const N: usize, T, const M: usize, U, Args0, Args1, Args2, Args3>: Sized {
    unsafe fn to_string(
        ret: Ptr<string>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Ptr<[i8; 2]>,
    );
}

pub trait ToStringWith2ArgsType<const N: usize, T, const M: usize, Args0, Args1, Args2>: Sized {
    unsafe fn to_string(ret: Ptr<string>, args: Args0, args_2: Args1, args_3: Args2);
}

pub trait ToStringWith6Args<
    const N: usize,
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
        ret: Ptr<string>,
        args: Args0,
        args_2: Ptr<string>,
        args_3: Args2,
        args_4: Ptr<T>,
        args_5: Args4,
        args_6: Ptr<U>,
        args_7: Args6,
    );
}

pub trait ToStringWith7Args<T, U, V, W, X, Y, Z, T2, Args0, Args1, Args2, Args3, Args4, Args5, Args6, Args7>:
    Sized
{
    unsafe fn to_string(
        ret: Ptr<string>,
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

pub trait ToStringWith6ArgsType<
    const N: usize,
    T,
    const M: usize,
    const K: usize,
    U,
    const L: usize,
    Args0,
    Args1,
    Args2,
    Args4,
    Args5,
    Args6,
>: Sized
{
    unsafe fn to_string(
        ret: Ptr<string>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Ptr<Type>,
        args_5: Args4,
        args_6: Ptr<U>,
        args_7: Args6,
    );
}

pub unsafe fn message_with_arg<Args0: Copy, T: Copy>(ret: Ptr<MessageBuilder>, kind: TorqueMessageKind, args: Ptr<T>)
where
    Ptr<string>: ToString<T, Args0>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToString<T, Args0>>::to_string(t.p(), args);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_with_4_args<Args0: Copy, Args3: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
) where
    Ptr<string>: ToStringWith3Args<T, U, V, W, Args0, Ptr<U>, Ptr<V>, Args3>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith3Args<T, U, V, W, Args0, Ptr<U>, Ptr<V>, Args3>>::to_string(
                    t.p(),
                    args,
                    args_2,
                    args_3,
                    args_4,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_with_6_args<Args3: Copy, Args5: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
) where
    Ptr<string>: ToStringWith5Args<T, U, V, W, X, Y, Ptr<T>, Ptr<U>, Ptr<V>, Args3, Ptr<X>, Args5>,
{
    {
        rt::temp!(t, string);
        ret.construct({
            <Ptr<string> as ToStringWith5Args<T, U, V, W, X, Y, Ptr<T>, Ptr<U>, Ptr<V>, Args3, Ptr<X>, Args5>>::to_string(t.p(), args, args_2, args_3, args_4, args_5, args_6);
            t.live()
        }, kind);
    }
}

pub unsafe fn message_with_2_args<T: Copy, U: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<T>,
    args_2: Ptr<U>,
) where
    Ptr<string>: ToStringWithArgs<T, U, Ptr<T>, Ptr<U>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(<Ptr<string> as ToStringWithArgs<T, U, Ptr<T>, Ptr<U>>>::to_string(t.p(), args, args_2));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_2<Args1: Copy, const N: usize, T: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
) where
    Ptr<string>: ToStringWithArgsString<N, T, Ptr<[i8; N]>, Args1>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWithArgsString<N, T, Ptr<[i8; N]>, Args1>>::to_string(t.p(), args, args_2);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_usize_string(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; 11]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 2]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 3]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 12]>,
    args_8: Ptr<usize>,
    args_9: Ptr<[i8; 10]>,
    args_10: Ptr<i32>,
    args_11: Ptr<[i8; 5]>,
    args_12: Ptr<i32>,
    args_13: Ptr<[i8; 11]>,
) {
    {
        rt::temp!(t, string);
        ret.construct(
            {
                to_string_string_ref_usize(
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
                    args_10,
                    args_11,
                    args_12,
                    args_13,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_i8<
    Args3: Copy,
    Args5: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    V: Copy,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<V>,
) where
    Ptr<string>:
        ToStringWith5ArgsIsize<N, T, M, U, K, V, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>, Args5>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(<Ptr<string> as ToStringWith5ArgsIsize<
                    N,
                    T,
                    M,
                    U,
                    K,
                    V,
                    Ptr<[i8; N]>,
                    Ptr<T>,
                    Ptr<[i8; M]>,
                    Args3,
                    Ptr<[i8; K]>,
                    Args5,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5, args_6));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message<Args1: Copy, const N: usize, T: Copy, U: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<U>,
) where
    Ptr<string>: ToStringWith2Args<N, T, U, Ptr<[i8; N]>, Args1, Ptr<U>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith2Args<N, T, U, Ptr<[i8; N]>, Args1, Ptr<U>>>::to_string(
                    t.p(),
                    args,
                    args_2,
                    args_3,
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_usize<
    Args7: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    const N2: usize,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; L]>,
    args_8: Ptr<U>,
    args_9: Ptr<[i8; N2]>,
) where
    Ptr<string>: ToStringWith8Args<
            N,
            M,
            T,
            K,
            L,
            U,
            N2,
            Ptr<[i8; N]>,
            Ptr<[i8; M]>,
            Ptr<T>,
            Ptr<[i8; K]>,
            Ptr<[i8; L]>,
            Args7,
            Ptr<[i8; N2]>,
        >,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith8Args<
                    N,
                    M,
                    T,
                    K,
                    L,
                    U,
                    N2,
                    Ptr<[i8; N]>,
                    Ptr<[i8; M]>,
                    Ptr<T>,
                    Ptr<[i8; K]>,
                    Ptr<[i8; L]>,
                    Args7,
                    Ptr<[i8; N2]>,
                >>::to_string(
                    t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_3<const N: usize, const M: usize, T: Copy, const K: usize>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
) where
    ostream: Shl<T>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                to_string_i8_3(t.p(), args, args_2, args_3, args_4, args_5);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind<
    Args1: Copy,
    Args3: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
) where
    Ptr<string>: ToStringWith4Args<N, T, M, U, K, Ptr<[i8; N]>, Args1, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith4Args<
                    N,
                    T,
                    M,
                    U,
                    K,
                    Ptr<[i8; N]>,
                    Args1,
                    Ptr<[i8; M]>,
                    Args3,
                    Ptr<[i8; K]>,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_ref<
    Args3: Copy,
    Args7: Copy,
    Args9: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    V: Copy,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<T>,
    args_7: Ptr<[i8; L]>,
    args_8: Ptr<T>,
    args_9: Ptr<U>,
    args_10: Ptr<V>,
) where
    Ptr<string>: ToStringWith9Args<
            N,
            M,
            T,
            K,
            L,
            U,
            V,
            Ptr<[i8; N]>,
            Ptr<[i8; M]>,
            Args3,
            Ptr<[i8; K]>,
            Ptr<T>,
            Ptr<[i8; L]>,
            Args7,
            Ptr<U>,
            Args9,
        >,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith9Args<
                    N,
                    M,
                    T,
                    K,
                    L,
                    U,
                    V,
                    Ptr<[i8; N]>,
                    Ptr<[i8; M]>,
                    Args3,
                    Ptr<[i8; K]>,
                    Ptr<T>,
                    Ptr<[i8; L]>,
                    Args7,
                    Ptr<U>,
                    Args9,
                >>::to_string(
                    t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_i8_3<const N: usize, T: Copy, const M: usize>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
) where
    Ptr<string>: ToStringWith3ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(
                    <Ptr<string> as ToStringWith3ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>>::to_string(
                        t.p(),
                        args,
                        args_2,
                        args_3,
                        args_4
                    )
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_torque_message_kind_2<const N: usize, T: Copy, const M: usize, U: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; 2]>,
) where
    Ptr<string>: ToStringWith4ArgsMut<N, T, M, U, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Ptr<U>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(<Ptr<string> as ToStringWith4ArgsMut<
                    N,
                    T,
                    M,
                    U,
                    Ptr<[i8; N]>,
                    Ptr<T>,
                    Ptr<[i8; M]>,
                    Ptr<U>,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_i8_2<const N: usize, T: Copy, const M: usize>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
) where
    Ptr<string>: ToStringWith2ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(
                    <Ptr<string> as ToStringWith2ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>>::to_string(
                        t.p(),
                        args,
                        args_2,
                        args_3
                    )
                );
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_3<
    Args3: Copy,
    Args5: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<U>,
    args_7: Ptr<[i8; L]>,
) where
    Ptr<string>:
        ToStringWith6Args<N, M, T, K, U, L, Ptr<[i8; N]>, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>, Args5, Ptr<[i8; L]>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith6Args<
                    N,
                    M,
                    T,
                    K,
                    U,
                    L,
                    Ptr<[i8; N]>,
                    Ptr<[i8; M]>,
                    Args3,
                    Ptr<[i8; K]>,
                    Args5,
                    Ptr<[i8; L]>,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_with_8_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
    args_7: Ptr<Z>,
    args_8: Ptr<T2>,
) where
    Ptr<string>:
        ToStringWith7Args<T, U, V, W, X, Y, Z, T2, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                <Ptr<string> as ToStringWith7Args<
                    T,
                    U,
                    V,
                    W,
                    X,
                    Y,
                    Z,
                    T2,
                    Ptr<T>,
                    Ptr<U>,
                    Ptr<V>,
                    Ptr<W>,
                    Ptr<X>,
                    Ptr<Y>,
                    Ptr<Z>,
                    Ptr<T2>,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_type<
    Args5: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    const K: usize,
    U: Copy,
    const L: usize,
>(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<U>,
    args_7: Ptr<[i8; L]>,
) where
    Ptr<string>:
        ToStringWith6ArgsType<N, T, M, K, U, L, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Ptr<[i8; K]>, Args5, Ptr<[i8; L]>>,
{
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(<Ptr<string> as ToStringWith6ArgsType<
                    N,
                    T,
                    M,
                    K,
                    U,
                    L,
                    Ptr<[i8; N]>,
                    Ptr<T>,
                    Ptr<[i8; M]>,
                    Ptr<[i8; K]>,
                    Args5,
                    Ptr<[i8; L]>,
                >>::to_string(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn message_type_2(
    ret: Ptr<MessageBuilder>,
    kind: TorqueMessageKind,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<string_view>,
    args_5: Ptr<[i8; 38]>,
    args_6: Ptr<Type>,
    args_7: Ptr<[i8; 5]>,
    args_8: Ptr<string_view>,
) {
    {
        rt::temp!(t, string);
        ret.construct(
            {
                rt::ok!(to_string_string_view_type(
                    t.p(),
                    args,
                    args_2,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8
                ));
                t.live()
            },
            kind,
        );
    }
}

pub unsafe fn error_with_arg<Args0: Copy, T: Copy>(ret: Ptr<MessageBuilder>, args: Ptr<T>)
where
    Ptr<string>: ToString<T, Args0>,
{
    message_with_arg::<Args0, _>(ret, TorqueMessageKind::Error, args);
}

pub unsafe fn error_with_4_args<Args3: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
) where
    Ptr<string>: ToStringWith3Args<T, U, V, W, Ptr<T>, Ptr<U>, Ptr<V>, Args3>,
{
    message_with_4_args::<Ptr<T>, Args3, _, _, _, _>(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4);
}

pub unsafe fn error_with_6_args<Args3: Copy, Args5: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
) where
    Ptr<string>: ToStringWith5Args<T, U, V, W, X, Y, Ptr<T>, Ptr<U>, Ptr<V>, Args3, Ptr<X>, Args5>,
{
    message_with_6_args::<Args3, Args5, _, _, _, _, _, _>(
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

pub unsafe fn error_with_2_args<T: Copy, U: Copy>(ret: Ptr<MessageBuilder>, args: Ptr<T>, args_2: Ptr<U>)
where
    Ptr<string>: ToStringWithArgs<T, U, Ptr<T>, Ptr<U>>,
{
    rt::ok!(message_with_2_args(ret, TorqueMessageKind::Error, args, args_2));
}

pub unsafe fn error_2<Args1: Copy, const N: usize, T: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
) where
    Ptr<string>: ToStringWithArgsString<N, T, Ptr<[i8; N]>, Args1>,
{
    message_2::<Args1, _, _>(ret, TorqueMessageKind::Error, args, args_2);
}

pub unsafe fn error_usize_string(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; 11]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 2]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 3]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 12]>,
    args_8: Ptr<usize>,
    args_9: Ptr<[i8; 10]>,
    args_10: Ptr<i32>,
    args_11: Ptr<[i8; 5]>,
    args_12: Ptr<i32>,
    args_13: Ptr<[i8; 11]>,
) {
    message_usize_string(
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
    Args3: Copy,
    Args5: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    V: Copy,
>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<V>,
) where
    Ptr<string>:
        ToStringWith5ArgsIsize<N, T, M, U, K, V, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>, Args5>,
{
    rt::ok!(message_i8::<Args3, Args5, _, _, _, _, _, _>(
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

pub unsafe fn error<Args1: Copy, const N: usize, T: Copy, const M: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
) where
    Ptr<string>: ToStringWith2Args<N, T, [i8; M], Ptr<[i8; N]>, Args1, Ptr<[i8; M]>>,
{
    message::<Args1, _, _, _>(ret, TorqueMessageKind::Error, args, args_2, args_3);
}

pub unsafe fn error_usize<
    Args7: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    const N2: usize,
>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; L]>,
    args_8: Ptr<U>,
    args_9: Ptr<[i8; N2]>,
) where
    Ptr<string>: ToStringWith8Args<
            N,
            M,
            T,
            K,
            L,
            U,
            N2,
            Ptr<[i8; N]>,
            Ptr<[i8; M]>,
            Ptr<T>,
            Ptr<[i8; K]>,
            Ptr<[i8; L]>,
            Args7,
            Ptr<[i8; N2]>,
        >,
{
    message_usize::<Args7, _, _, _, _, _, _, _>(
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

pub unsafe fn error_i8_4<const N: usize, const M: usize, T: Copy, const K: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
) where
    ostream: Shl<T>,
{
    message_torque_message_kind_3(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn error_i8_2<Args1: Copy, Args3: Copy, const N: usize, T: Copy, const M: usize, U: Copy, const K: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
) where
    Ptr<string>: ToStringWith4Args<N, T, M, U, K, Ptr<[i8; N]>, Args1, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>>,
{
    message_torque_message_kind::<Args1, Args3, _, _, _, _, _>(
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
    Args3: Copy,
    Args7: Copy,
    Args9: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    const L: usize,
    U: Copy,
    V: Copy,
>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<T>,
    args_7: Ptr<[i8; L]>,
    args_8: Ptr<T>,
    args_9: Ptr<U>,
    args_10: Ptr<V>,
) where
    Ptr<string>: ToStringWith9Args<
            N,
            M,
            T,
            K,
            L,
            U,
            V,
            Ptr<[i8; N]>,
            Ptr<[i8; M]>,
            Args3,
            Ptr<[i8; K]>,
            Ptr<T>,
            Ptr<[i8; L]>,
            Args7,
            Ptr<U>,
            Args9,
        >,
{
    message_ref::<Args3, Args7, Args9, _, _, _, _, _, _, _>(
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

pub unsafe fn error_4<const N: usize, T: Copy, const M: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
) where
    Ptr<string>: ToStringWith3ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    rt::ok!(message_i8_3(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4));
}

pub unsafe fn error_i8_3<const N: usize, T: Copy, const M: usize, U: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; 2]>,
) where
    Ptr<string>: ToStringWith4ArgsMut<N, T, M, U, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Ptr<U>>,
{
    rt::ok!(message_torque_message_kind_2(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn error_i8_i8<const N: usize, T: Copy, const M: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
) where
    Ptr<string>: ToStringWith2ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    rt::ok!(message_i8_2(ret, TorqueMessageKind::Error, args, args_2, args_3));
}

pub unsafe fn error_3<
    Args3: Copy,
    Args5: Copy,
    const N: usize,
    const M: usize,
    T: Copy,
    const K: usize,
    U: Copy,
    const L: usize,
>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<U>,
    args_7: Ptr<[i8; L]>,
) where
    Ptr<string>:
        ToStringWith6Args<N, M, T, K, U, L, Ptr<[i8; N]>, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>, Args5, Ptr<[i8; L]>>,
{
    message_3::<Args3, Args5, _, _, _, _, _, _>(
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

pub unsafe fn error_with_8_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
    args_7: Ptr<Z>,
    args_8: Ptr<T2>,
) where
    Ptr<string>:
        ToStringWith7Args<T, U, V, W, X, Y, Z, T2, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
{
    message_with_8_args(ret, TorqueMessageKind::Error, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
}

pub unsafe fn error_type<
    Args5: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    const K: usize,
    U: Copy,
    const L: usize,
>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<U>,
    args_7: Ptr<[i8; L]>,
) where
    Ptr<string>:
        ToStringWith6ArgsType<N, T, M, K, U, L, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Ptr<[i8; K]>, Args5, Ptr<[i8; L]>>,
{
    rt::ok!(message_type::<Args5, _, _, _, _, _, _>(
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

pub unsafe fn error_type_2(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 3]>,
    args_4: Ptr<string_view>,
    args_5: Ptr<[i8; 38]>,
    args_6: Ptr<Type>,
    args_7: Ptr<[i8; 5]>,
    args_8: Ptr<string_view>,
) {
    rt::ok!(message_type_2(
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

pub unsafe fn lint_2<const N: usize>(ret: Ptr<MessageBuilder>, args: Ptr<[i8; N]>) {
    message_with_arg::<Ptr<[i8; N]>, _>(ret, TorqueMessageKind::Lint, args);
}

pub unsafe fn lint_3<const N: usize, T: Copy>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<T>,
) where
    Ptr<string>: ToStringWith2Args<N, string, T, Ptr<[i8; N]>, Ptr<string>, Ptr<T>>,
{
    message::<Ptr<string>, N, string, T>(ret, TorqueMessageKind::Lint, args, args_2, args_3);
}

pub unsafe fn lint<const N: usize>(ret: Ptr<MessageBuilder>, args: Ptr<[i8; N]>, args_2: Ptr<string>) {
    message_2::<Ptr<string>, _, _>(ret, TorqueMessageKind::Lint, args, args_2);
}

pub unsafe fn lint_string(
    ret: Ptr<MessageBuilder>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 3]>,
    args_3: Ptr<string>,
    args_4: Ptr<[i8; 20]>,
    args_5: Ptr<string>,
    args_6: Ptr<[i8; 21]>,
) {
    message_with_6_args::<Ptr<[i8; 20]>, Ptr<[i8; 21]>, _, _, _, _, _, _>(
        ret,
        TorqueMessageKind::Lint,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
    );
}

pub unsafe fn lint_string_basic_string<const N: usize>(
    ret: Ptr<MessageBuilder>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 2]>,
    args_3: Ptr<string>,
    args_4: Ptr<[i8; N]>,
) {
    message_with_4_args::<string, Ptr<[i8; N]>, _, _, _, _>(ret, TorqueMessageKind::Lint, args, args_2, args_3, args_4);
}

pub unsafe fn report_error_with_arg<Args0: Copy, T: Copy>(args: Ptr<T>)
where
    Ptr<string>: ToString<T, Args0>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_with_arg::<Args0, _>(t.p(), args);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_3<Args3: Copy, const N: usize, T: Copy, const M: usize, U: Copy>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
) where
    Ptr<string>: ToStringWith3Args<[i8; N], T, [i8; M], U, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Args3>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_with_4_args::<Args3, _, _, _, _>(t.p(), args, args_2, args_3, args_4);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_with_6_args<Args5: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
) where
    Ptr<string>: ToStringWith5Args<T, U, V, W, X, Y, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>, Args5>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_with_6_args::<Ptr<W>, Args5, _, _, _, _, _, _>(t.p(), args, args_2, args_3, args_4, args_5, args_6);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_with_2_args<T: Copy, U: Copy>(args: Ptr<T>, args_2: Ptr<U>)
where
    Ptr<string>: ToStringWithArgs<T, U, Ptr<T>, Ptr<U>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_with_2_args(t.p(), args, args_2));
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_4<Args1: Copy, const N: usize, T: Copy>(args: Ptr<[i8; N]>, args_2: Ptr<T>)
where
    Ptr<string>: ToStringWithArgsString<N, T, Ptr<[i8; N]>, Args1>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_2::<Args1, _, _>(t.p(), args, args_2);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_2<Args5: Copy, const N: usize, T: Copy, const M: usize, U: Copy, const K: usize, V: Copy>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<V>,
) where
    Ptr<string>:
        ToStringWith5ArgsIsize<N, T, M, U, K, V, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>, Ptr<U>, Ptr<[i8; K]>, Args5>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_i8::<Ptr<U>, Args5, _, _, _, _, _, _>(t.p(), args, args_2, args_3, args_4, args_5, args_6));
            t.live()
        })
        .throw();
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
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; K]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; L]>,
    args_8: Ptr<U>,
    args_9: Ptr<[i8; N2]>,
) where
    Ptr<string>: ToStringWith8Args<
            N,
            M,
            T,
            K,
            L,
            U,
            N2,
            Ptr<[i8; N]>,
            Ptr<[i8; M]>,
            Ptr<T>,
            Ptr<[i8; K]>,
            Ptr<[i8; L]>,
            Ptr<U>,
            Ptr<[i8; N2]>,
        >,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_usize::<Ptr<U>, _, _, _, _, _, _, _>(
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
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error<Args1: Copy, const N: usize, T: Copy, const M: usize>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
) where
    Ptr<string>: ToStringWith2Args<N, T, [i8; M], Ptr<[i8; N]>, Args1, Ptr<[i8; M]>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error::<Args1, _, _, _>(t.p(), args, args_2, args_3);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_i32(
    args: Ptr<[i8; 13]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 40]>,
    args_4: Ptr<i32>,
    args_5: Ptr<[i8; 2]>,
) {
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_i8_4(t.p(), args, args_2, args_3, args_4, args_5);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8<
    Args1: Copy,
    Args3: Copy,
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<U>,
    args_5: Ptr<[i8; K]>,
) where
    Ptr<string>: ToStringWith4Args<N, T, M, U, K, Ptr<[i8; N]>, Args1, Ptr<[i8; M]>, Args3, Ptr<[i8; K]>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_i8_2::<Args1, Args3, _, _, _, _, _>(t.p(), args, args_2, args_3, args_4, args_5);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_string(
    args: Ptr<[i8; 14]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 14]>,
    args_4: Ptr<string>,
    args_5: Ptr<[i8; 48]>,
    args_6: Ptr<string>,
    args_7: Ptr<[i8; 21]>,
    args_8: Ptr<string>,
    args_9: Ptr<string>,
    args_10: Ptr<[i8; 2]>,
) {
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_ref::<Ptr<string>, string, Ptr<[i8; 2]>, _, _, _, _, _, _, _>(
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
                args_10,
            );
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_type<const N: usize, T: Copy, const M: usize>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<Type>,
) where
    Ptr<string>: ToStringWith3ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_4(t.p(), args, args_2, args_3, args_4));
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_2<const N: usize, const M: usize, T: Copy>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
    args_4: Ptr<T>,
    args_5: Ptr<[i8; 2]>,
) where
    Ptr<ostream>: OpShl<T>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_i8_3(t.p(), args, args_2, args_3, args_4, args_5));
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_i8_3<const N: usize, T: Copy, const M: usize>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<T>,
    args_3: Ptr<[i8; M]>,
) where
    Ptr<string>: ToStringWith2ArgsType<N, T, M, Ptr<[i8; N]>, Ptr<T>, Ptr<[i8; M]>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_i8_i8(t.p(), args, args_2, args_3));
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_with_8_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
    args_4: Ptr<W>,
    args_5: Ptr<X>,
    args_6: Ptr<Y>,
    args_7: Ptr<Z>,
    args_8: Ptr<T2>,
) where
    Ptr<string>:
        ToStringWith7Args<T, U, V, W, X, Y, Z, T2, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
{
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_with_8_args(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_type_type(
    args: Ptr<[i8; 45]>,
    args_2: Ptr<Type>,
    args_3: Ptr<[i8; 21]>,
    args_4: Ptr<Type>,
    args_5: Ptr<[i8; 16]>,
    args_6: Ptr<usize>,
    args_7: Ptr<[i8; 2]>,
) {
    rt::temp!(t, MessageBuilder);
    {
        ({
            rt::ok!(error_type::<usize, _, _, _, _, _, _>(t.p(), args, args_2, args_3, args_4, args_5, args_6, args_7));
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

pub unsafe fn report_error_type_vector(
    args: Ptr<[i8; 7]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; 57]>,
    args_4: Ptr<TypeVector>,
    args_5: Ptr<[i8; 2]>,
) -> ! {
    rt::temp!(t, MessageBuilder);
    {
        ({
            error_i8_2::<Ptr<string>, Ptr<TypeVector>, _, _, _, _, _>(t.p(), args, args_2, args_3, args_4, args_5);
            t.live()
        })
        .throw();
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator<T> {
    pub storage: unordered_set<T, hash<T>, equal_to<T>, allocator<T>, __hash_table<T, hash<T>, equal_to<T>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> Deduplicator<T> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.storage.construct_move(other.storage.p()); }

    #[inline]
    pub unsafe fn new() -> Self { Self { storage: unordered_set::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.storage.destroy_4();
    }

    #[inline]
    pub unsafe fn add(&self, x: Ptr<T>) -> Ptr<T>
    where
        unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>>: rt::Destroy,
        Ptr<T>: HashValueWithValue + ConstructAtJsonObject<Ptr<T>, T>,
        equal_to<T>: CallBuiltinPointerType<T>,
    {
        self.storage.insert_2(x).first.deref()
    }
}

impl<T: Copy> rt::Destroy for Deduplicator<T>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator<T>) { Deduplicator::<T>::destroy(&*this) }
}

pub unsafe fn dereference_if_pointer(x: Ptr<Type>) -> Ptr<Type> { x }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor<T, L> {
    pub list: Ptr<T>,
    pub separator: Ptr<string>,
    pub transformer: L,
}

pub type ListPrintAdaptorEmitBlockWithDeclarationsClosure =
    ListPrintAdaptor<vector<string, allocator<string>>, Ptr<EmitBlockWithDeclarationsClosure>>;

pub type ListPrintAdaptorPrintListClosure =
    ListPrintAdaptor<vector<string, allocator<string>>, PrintListClosure<vector<string, allocator<string>>>>;

pub type ListPrintAdaptorPrintCallCsaMacroAndBranchInstructionClosure =
    ListPrintAdaptor<vector<Ptr<Block>, allocator<Ptr<Block>>>, Ptr<PrintCallCsaMacroAndBranchInstructionClosure>>;

#[inline]
pub unsafe fn print_type_vector_3(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        rt::ok!(print_type(os, dereference_if_pointer(l.transformer.call(*e))));
    }
    os
}

#[inline]
pub unsafe fn print_generic_parameters(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptor<GenericParameters, Ptr<PrintGenericCallableClosure>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        {
            rt::temp!(t, string);
            print_string(os, {
                l.transformer.call(t.p(), e);
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_type_vector(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptor<TypeVector, Option<unsafe fn(*mut string, *const Type)>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        {
            rt::temp!(t, string);
            print_string(os, {
                rt::ok!(rt::known(l.transformer)(t.p().raw(), (*e).raw()));
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_block(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptorPrintCallCsaMacroAndBranchInstructionClosure>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        os.shl_usize(l.transformer.call(*e));
    }
    os
}

#[inline]
pub unsafe fn print_type_vector_2(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptor<TypeVector, Ptr<PrintCallIntrinsicInstructionClosure>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        rt::ok!(print_type(os, l.transformer.call(*e)));
    }
    os
}

#[inline]
pub unsafe fn print_string_vector(os: Ptr<ostream>, l: Ptr<ListPrintAdaptorPrintListClosure>) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        {
            rt::temp!(t, string);
            print_string(os, {
                l.transformer.call(t.p(), e);
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_string_vector_2(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptorEmitBlockWithDeclarationsClosure>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        {
            rt::temp!(t, string);
            print_string(os, {
                l.transformer.call(t.p(), e);
                t.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn print_string_pair(
    os: Ptr<ostream>,
    l: Ptr<ListPrintAdaptor<VectorStringPairString, Ptr<WriteFunctionHeadClosure>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for e in rt::each(l.list.begin().__i, l.list.end().__i) {
        if first {
            first = false;
        } else {
            print_string(os, l.separator);
        }
        {
            rt::temp!(t, string);
            print_string(os, {
                l.transformer.call(t.p(), e);
                t.live()
            });
        }
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlWithValue<GenericParameter, PrintGenericCallableClosure, GenericParameters, Ptr<PrintGenericCallableClosure>>: op_shl(os: Self, l: Ptr<ListPrintAdaptor<GenericParameters, Ptr<PrintGenericCallableClosure>>>) -> Self = print_generic_parameters);
rt::forward!(Ptr<ostream> as PrintTypeVector<Option<unsafe fn(*mut string, *const Type)>>: print_type_vector(os: Self, l: Ptr<ListPrintAdaptor<TypeVector, Option<unsafe fn(*mut string, *const Type)>>>) -> Self = print_type_vector);
rt::forward!(Ptr<ostream> as OpShlWithValue<Ptr<Block>, PrintCallCsaMacroAndBranchInstructionClosure, vector<Ptr<Block>, allocator<Ptr<Block>>>, Ptr<PrintCallCsaMacroAndBranchInstructionClosure>>: op_shl(os: Self, l: Ptr<ListPrintAdaptorPrintCallCsaMacroAndBranchInstructionClosure>) -> Self = print_block);
rt::forward!(Ptr<ostream> as PrintTypeVector<Ptr<PrintCallIntrinsicInstructionClosure>>: print_type_vector(os: Self, l: Ptr<ListPrintAdaptor<TypeVector, Ptr<PrintCallIntrinsicInstructionClosure>>>) -> Self = print_type_vector_2);
rt::forward!(Ptr<ostream> as OpShlWithValue<string, EmitBlockWithDeclarationsClosure, vector<string, allocator<string>>, Ptr<EmitBlockWithDeclarationsClosure>>: op_shl(os: Self, l: Ptr<ListPrintAdaptorEmitBlockWithDeclarationsClosure>) -> Self = print_string_vector_2);
rt::forward!(Ptr<ostream> as OpShlWithValue<pair<string, string>, WriteFunctionHeadClosure, VectorStringPairString, Ptr<WriteFunctionHeadClosure>>: op_shl(os: Self, l: Ptr<ListPrintAdaptor<VectorStringPairString, Ptr<WriteFunctionHeadClosure>>>) -> Self = print_string_pair);

pub unsafe fn print_list<T: Copy>(
    list: Ptr<vector<T, allocator<T>>>,
    separator: Ptr<string>,
) -> ListPrintAdaptor<vector<T, allocator<T>>, PrintListClosure<vector<T, allocator<T>>>> {
    let id = PrintListClosure::<vector<T, allocator<T>>> { _empty: 0, _of: PhantomData };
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
    pub _of: PhantomData<T>,
}

impl PrintListClosure<TypeVector> {
    #[inline]
    pub unsafe fn call(&self, el: Ptr<Type>) -> Ptr<Type> { el }
}

impl PrintListClosure<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, el: Ptr<string>) { *ret.m() = string::new_copy(el); }
}

pub unsafe fn print_list_with_transformer<T: Copy, U: Copy>(
    list: Ptr<vector<T, allocator<T>>>,
    separator: Ptr<string>,
    transformer: U,
) -> ListPrintAdaptor<vector<T, allocator<T>>, U> {
    ListPrintAdaptor::<vector<T, allocator<T>>, U> { list, separator, transformer }
}

pub trait OpShlWithValue<T, U, T_2, L>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, l: Ptr<ListPrintAdaptor<T_2, L>>) -> Ptr<ostream>;
}

pub trait PrintTypeVector<L>: Sized {
    unsafe fn print_type_vector(os: Ptr<ostream>, l: Ptr<ListPrintAdaptor<TypeVector, L>>) -> Ptr<ostream>;
}

pub unsafe fn print_comma_separated_list_with_transform<C: Copy, T: Copy>(
    os: Ptr<ostream>,
    list: Ptr<vector<T, allocator<T>>>,
    transform: Ptr<C>,
) where
    Ptr<ostream>: OpShlWithValue<T, C, vector<T, allocator<T>>, Ptr<C>>,
{
    <Ptr<ostream> as OpShlWithValue<T, C, vector<T, allocator<T>>, Ptr<C>>>::op_shl(
        os,
        Ptr::to(&mut print_list_with_transformer(
            list,
            Ptr::to(&mut rt::scoped(string::with_value(c", ".p(), rt::zeroed!(allocator<i8>))).0),
            transform,
        )),
    );
}

pub unsafe fn print_comma_separated_list_with_transform_type_vector<T: Copy>(
    os: Ptr<ostream>,
    list: Ptr<TypeVector>,
    transform: T,
) where
    Ptr<ostream>: PrintTypeVector<T>,
{
    rt::ok!(<Ptr<ostream> as PrintTypeVector<T>>::print_type_vector(
        os,
        Ptr::to(&mut print_list_with_transformer::<_, T>(
            list,
            Ptr::to(&mut rt::scoped(string::with_value(c", ".p(), rt::zeroed!(allocator<i8>))).0),
            transform
        ))
    ));
}

pub unsafe fn print_comma_separated_list_type_vector(os: Ptr<ostream>, list: Ptr<TypeVector>) {
    rt::ok!(print_type_vector_3(
        os,
        Ptr::to(&mut print_list(
            list,
            Ptr::to(&mut rt::scoped(string::with_value(c", ".p(), rt::zeroed!(allocator<i8>))).0)
        ))
    ));
}

pub unsafe fn print_comma_separated_list_string(os: Ptr<ostream>, list: Ptr<vector<string, allocator<string>>>) {
    print_string_vector(
        os,
        Ptr::to(&mut print_list(
            list,
            Ptr::to(&mut rt::scoped(string::with_value(c", ".p(), rt::zeroed!(allocator<i8>))).0),
        )),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BottomOffset {
    pub offset: usize,
}

impl BottomOffset {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().offset = self.offset.wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn add(self, x: usize) -> Self { Self { offset: self.offset.wrapping_add(x) } }

    #[inline]
    // DCHECK_LE(x, offset);
    pub unsafe fn sub(self, x: usize) -> Self { Self { offset: self.offset.wrapping_sub(x) } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.offset < other.offset }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.offset == other.offset }
}

#[inline]
pub unsafe fn print_bottom_offset(out: Ptr<ostream>, from_bottom: BottomOffset) -> Ptr<ostream> {
    print_str(print_str(out, c"BottomOffset{".p()).shl_usize(from_bottom.offset), c"}".p())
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
    // DCHECK_LE(begin, end);
    pub unsafe fn new(begin: BottomOffset, end: BottomOffset) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.begin.eq(other.begin) && self.end.eq(other.end) }

    #[inline]
    pub unsafe fn extend(&self, adjacent: Self) {
        rt::dcheck!(self.end.eq(adjacent.begin));
        self.m().end = adjacent.end;
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.end.offset.wrapping_sub(self.begin.offset) }

    #[inline]
    pub unsafe fn begin(self) -> BottomOffset { self.begin }

    #[inline]
    pub unsafe fn end(self) -> BottomOffset { self.end }
}

#[inline]
pub unsafe fn print_stack_range(out: Ptr<ostream>, range: StackRange) -> Ptr<ostream> {
    print_str(
        print_bottom_offset(
            print_str(print_bottom_offset(print_str(out, c"StackRange{".p()), range.begin()), c", ".p()),
            range.end(),
        ),
        c"}".p(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack<T> {
    pub elements: vector<T, allocator<T>>,
}

impl<T: Copy> Stack<T> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { elements: vector::new_move(other.elements.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>>: rt::Destroy,
    {
        Self { elements: vector::new_copy_2(other.elements.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        self.elements.assign_value_2(other.elements.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.elements.destroy_3(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { elements: vector::new() } }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.elements.size() }

    #[inline]
    pub unsafe fn peek(&self, from_bottom: BottomOffset) -> Ptr<T> { self.elements.at_2(from_bottom.offset) }

    #[inline]
    pub unsafe fn poke(&self, from_bottom: BottomOffset, x: T) { *self.elements.at_mut_2(from_bottom.offset).m() = x; }

    #[inline]
    // DCHECK_GE(Size(), slot_count);
    pub unsafe fn top_range(&self, slot_count: usize) -> StackRange {
        StackRange::new(self.above_top().sub(slot_count), self.above_top())
    }

    #[inline]
    pub unsafe fn top(&self) -> Ptr<T> { self.peek(self.above_top().sub(1)) }

    #[inline]
    pub unsafe fn pop(&self) -> T {
        let result = *self.elements.back_mut();
        self.elements.pop_back();
        result
    }

    #[inline]
    pub unsafe fn pop_many(&self, ret: Ptr<vector<T, allocator<T>>>, count: usize)
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + Resize,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
    {
        // DCHECK_GE(elements.size(), count);
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        ret.reserve_3(count);
        let it: __wrap_iter<Ptr<T>> = self.elements.end_mut().sub(count as isize);
        while !eq_wrap_iter(it, self.elements.end_mut()) {
            ret.push_back_move_3(it.deref());
            it.inc();
        }
        <vector<T, allocator<T>> as Resize>::resize(&self.elements, self.elements.size().wrapping_sub(count));
        core::mem::forget(_result);
    }

    /// The invalid offset above the top element. This is useful for StackRange.
    #[inline]
    pub unsafe fn above_top(&self) -> BottomOffset { BottomOffset { offset: self.size() } }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn delete_range(&self, range: StackRange)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAtType,
    {
        // DCHECK_LE(range.end(), above_top());
        if range.size() == 0 {
            return;
        }
        let i: BottomOffset = range.end();
        while i.lt(self.above_top()) {
            *self.elements.index_mut(i.offset.wrapping_sub(range.size())).m() = *self.elements.index_mut(i.offset);
            i.inc();
        }
        self.elements.resize_usize_3(self.elements.size().wrapping_sub(range.size()));
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.elements.data() }
}

impl Stack<Ptr<Type>> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.elements.assign_move_move_2(other.elements.p());
        self.p()
    }

    #[inline]
    pub unsafe fn push(&self, x: Ptr<Type>) { self.elements.push_back_move_4(x); }

    #[inline]
    pub unsafe fn push_many(&self, v: Ptr<TypeVector>) -> StackRange {
        for x in rt::each(v.begin().__i, v.end().__i) {
            self.push(*x);
        }
        self.top_range(v.size())
    }

    #[inline]
    pub unsafe fn pop_many_type(&self, ret: Ptr<TypeVector>, count: usize) {
        // DCHECK_GE(elements.size(), count);
        *ret.m() = TypeVector::new();
        let _result = rt::guard(ret);
        ret.reserve_3(count);
        let it: __wrap_iter<Ptr<Ptr<Type>>> = self.elements.end_mut().sub(count as isize);
        while !eq_wrap_iter(it, self.elements.end_mut()) {
            ret.push_back_move_4(*it.deref());
            it.inc();
        }
        self.elements.resize_usize_3(self.elements.size().wrapping_sub(count));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.elements.p(), other.elements.p()) }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<Ptr<Type>> { self.elements.data_mut() }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<Ptr<Type>> { self.begin_mut().add(self.elements.size()) }
}

impl Stack<string> {
    #[inline]
    pub unsafe fn new_copy_string(other: Ptr<Self>) -> Self {
        Self { elements: vector::new_copy_3(other.elements.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.elements.assign_move_vector(other.elements.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy_string(&self) { self.elements.destroy_4(); }

    #[inline]
    pub unsafe fn poke_string(&self, from_bottom: BottomOffset, x: Ptr<string>) {
        self.elements.at_mut_2(from_bottom.offset).assign_move(x);
    }

    #[inline]
    pub unsafe fn push(&self, x: Ptr<string>) { self.elements.push_back_move_3(x); }

    #[inline]
    pub unsafe fn push_many(&self, v: Ptr<vector<string, allocator<string>>>) -> StackRange {
        for x in rt::each(v.begin().__i, v.end().__i) {
            self.push(Ptr::to(&mut rt::scoped(string::new_copy(x)).0));
        }
        self.top_range(v.size())
    }

    #[inline]
    pub unsafe fn pop_string(&self, ret: Ptr<string>) {
        *ret.m() = string::new_move(self.elements.back_mut());
        let _result = rt::guard(ret);
        self.elements.pop_back_2();
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn delete_range_string(&self, range: StackRange) {
        // DCHECK_LE(range.end(), above_top());
        if range.size() == 0 {
            return;
        }
        let i: BottomOffset = range.end();
        while i.lt(self.above_top()) {
            self.elements.index_mut(i.offset.wrapping_sub(range.size())).assign_move(self.elements.index_mut(i.offset));
            i.inc();
        }
        self.elements.resize_string(self.elements.size().wrapping_sub(range.size()));
    }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<string> { self.begin().add(self.elements.size()) }
}

impl<T: Copy> NewWithZone<Ptr<Stack<T>>, false, (), (), (), false> for Stack<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<Stack<T>>) -> Self { Stack::<T>::new_copy(other) }
}

rt::forward!(Stack<Ptr<Type>> as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(Stack<DefinitionLocation> as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(Stack<string> as Destroy_5: destroy(&self) = Self::destroy_string);

impl Stack<DefinitionLocation> {
    #[inline]
    pub unsafe fn push(&self, mut x: DefinitionLocation) { self.elements.push_back_move_3(x.p()); }
}

impl rt::Destroy for Stack<Ptr<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<Ptr<Type>>) { Stack::<Ptr<Type>>::destroy(&*this) }
}

impl rt::Destroy for Stack<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<string>) { Stack::<string>::destroy_string(&*this) }
}

impl rt::Destroy for Stack<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<DefinitionLocation>) { Stack::<DefinitionLocation>::destroy(&*this) }
}

pub trait Resize: Sized {
    unsafe fn resize(&self, __new_size: usize);
}

pub static BASE_NAMESPACE_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"base".as_ptr()));

pub static TEST_NAMESPACE_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"test".as_ptr()));

/// Erase elements of a container that has a constant-time erase function, like
/// std::set or std::list. Calling this on std::vector would have quadratic
/// complexity.
pub unsafe fn erase_if(container: Ptr<SetType>, f: ExtendClosure) {
    let mut it: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = container.begin_mut();
    while ne_tree_const_iterator(it, container.end_mut()) {
        if f.call(*it.deref()) {
            it = container.erase_type(it);
        } else {
            it.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf {
    pub base: streambuf,
    pub buffer: [i8; 64],
}

rt::derives!(NullStreambuf, base: streambuf);

impl NullStreambuf {
    #[inline]
    pub unsafe fn construct(&self) {
        streambuf::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NULL_STREAMBUF_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { streambuf::destroy(self); }

    #[inline]
    pub unsafe fn overflow(&self, c: i32) -> i32 {
        self.setp(self.buffer.p().cast(), self.buffer.p().cast::<i8>().add(rt::len(self.buffer.p())));
        if c == CharTraitsI8::eof() { 0 } else { c }
    }
}

pub static NULL_STREAMBUF_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque13NullStreambufE",
        STREAMBUF_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambufVtable {
    pub destroy: unsafe extern "C" fn(*mut NullStreambuf),
    pub delete: unsafe extern "C" fn(*mut NullStreambuf),
    pub imbue: unsafe extern "C" fn(*mut NullStreambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut NullStreambuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut NullStreambuf, streampos, u32) -> streampos,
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
    unsafe fn destroy(this: *mut NullStreambuf) { NullStreambuf::destroy(&*this) }
}

unsafe extern "C" fn null_streambuf_vtable_destroy(p0: *mut NullStreambuf) { (*p0).destroy() }
unsafe extern "C" fn null_streambuf_vtable_delete(p0: *mut NullStreambuf) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn null_streambuf_vtable_imbue(p0: *mut NullStreambuf, p1: *const locale) {
    Ptr::new(p0 as *mut streambuf).imbue(Ptr::new(p1))
}
unsafe extern "C" fn null_streambuf_vtable_setbuf(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    let p_ = Ptr::new(p0 as *mut streambuf).setbuf(Ptr::new(p1), p2);
    p_.raw()
}
unsafe extern "C" fn null_streambuf_vtable_seekoff(
    p0: *mut NullStreambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekoff(p1, p2, p3)
}
unsafe extern "C" fn null_streambuf_vtable_seekpos(p0: *mut NullStreambuf, p1: streampos, p2: u32) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekpos(p1, p2)
}
unsafe extern "C" fn null_streambuf_vtable_sync(p0: *mut NullStreambuf) -> i32 { Ptr::new(p0 as *mut streambuf).sync() }
unsafe extern "C" fn null_streambuf_vtable_showmanyc(p0: *mut NullStreambuf) -> isize {
    Ptr::new(p0 as *mut streambuf).showmanyc()
}
unsafe extern "C" fn null_streambuf_vtable_xsgetn(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> isize {
    Ptr::new(p0 as *mut streambuf).xsgetn(Ptr::new(p1), p2)
}
unsafe extern "C" fn null_streambuf_vtable_underflow(p0: *mut NullStreambuf) -> i32 {
    Ptr::new(p0 as *mut streambuf).underflow()
}
unsafe extern "C" fn null_streambuf_vtable_uflow(p0: *mut NullStreambuf) -> i32 {
    Ptr::new(p0 as *mut streambuf).uflow()
}
unsafe extern "C" fn null_streambuf_vtable_pbackfail(p0: *mut NullStreambuf, p1: i32) -> i32 {
    Ptr::new(p0 as *mut streambuf).pbackfail(p1)
}
unsafe extern "C" fn null_streambuf_vtable_xsputn(p0: *mut NullStreambuf, p1: *const i8, p2: isize) -> isize {
    Ptr::new(p0 as *mut streambuf).xsputn(Ptr::new(p1), p2)
}
unsafe extern "C" fn null_streambuf_vtable_overflow(p0: *mut NullStreambuf, p1: i32) -> i32 { (*p0).overflow(p1) }
pub static NULL_STREAMBUF_VTABLE: rt::Const<(rt::VTable<NullStreambufVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NULL_STREAMBUF_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    pub vptr: Ptr<rt::Table>,
    pub buffer: NullStreambuf,
    pub base: ios,
}

rt::derives!(NullOStream, base: ios);

impl NullOStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(NULL_O_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.buffer.destroy();
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base(NULL_O_STREAM_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.buffer.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.buffer.construct();
    }
}

pub static NULL_O_STREAM_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11NullOStreamE", OSTREAM_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut NullOStream),
    pub delete: unsafe extern "C" fn(*mut NullOStream),
}

impl rt::Destroy for NullOStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullOStream) { NullOStream::destroy(&*this) }
}

unsafe extern "C" fn null_o_stream_vtt_destroy(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn null_o_stream_vtt_delete(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn null_o_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(136).cast::<ostream>().destroy()
}
unsafe extern "C" fn null_o_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(136).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(136).cast::<rt::c_void>());
}
static NULL_O_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [136],
            offset_to_top: 0,
            type_info: OSTREAM_TYPE_INFO.p().raw() as *const rt::TypeInfo,
            slots: OstreamVtable { destroy: null_o_stream_vtt_destroy, delete: null_o_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-136],
            offset_to_top: -136,
            type_info: OSTREAM_TYPE_INFO.p().raw() as *const rt::TypeInfo,
            slots: IosVtable { destroy: null_o_stream_vtt_destroy_2, delete: null_o_stream_vtt_delete_2 },
        },
    ));
pub static NULL_O_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(NULL_O_STREAM_VTABLE)),
    Ptr::new(rt::table!(NULL_O_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(NULL_O_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(NULL_O_STREAM_VTABLE, 1)),
]);

unsafe extern "C" fn null_o_stream_vtable_destroy(p0: *mut NullOStream) { (*p0).destroy() }
unsafe extern "C" fn null_o_stream_vtable_delete(p0: *mut NullOStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn null_o_stream_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(NullOStream, base)).cast::<NullOStream>().destroy()
}
unsafe extern "C" fn null_o_stream_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(NullOStream, base)).cast::<NullOStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(NullOStream, base)).cast::<rt::c_void>());
}
pub static NULL_O_STREAM_VTABLE: rt::Const<(rt::VTableOf<NullOStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(NullOStream, base) as isize],
            offset_to_top: 0,
            type_info: NULL_O_STREAM_TYPE_INFO.p().raw() as *const rt::TypeInfo,
            slots: NullOStreamVtable { destroy: null_o_stream_vtable_destroy, delete: null_o_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(NullOStream, base) as isize)],
            offset_to_top: -(offset_of!(NullOStream, base) as isize),
            type_info: NULL_O_STREAM_TYPE_INFO.p().raw() as *const rt::TypeInfo,
            slots: IosVtable { destroy: null_o_stream_vtable_destroy_2, delete: null_o_stream_vtable_delete_2 },
        },
    ));

#[inline]
pub unsafe fn string_starts_with(s: Ptr<string>, prefix: Ptr<string>) -> bool {
    if s.size() < prefix.size() {
        return false;
    }
    {
        rt::temp!(t, string);
        crate::lib::string::eq(
            {
                s.substr(t.p(), 0, prefix.size());
                t.live()
            },
            prefix,
        )
    }
}

#[inline]
pub unsafe fn string_ends_with(s: Ptr<string>, suffix: Ptr<string>) -> bool {
    if s.size() < suffix.size() {
        return false;
    }
    {
        rt::temp!(t, string);
        crate::lib::string::eq(
            {
                s.substr(t.p(), s.size().wrapping_sub(suffix.size()), usize::MAX);
                t.live()
            },
            suffix,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfDefScope {
    pub os: Ptr<ostream>,
    pub d: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceScope {
    pub os: Ptr<ostream>,
    pub d: vector<string, allocator<string>>,
}

impl rt::Destroy for NamespaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceScope) {
        let _hidden = rt::hide_thrown();
        NamespaceScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub os: Ptr<ostream>,
    pub d: string,
}

impl rt::Destroy for IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        IncludeGuardScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeObjectMacrosScope {
    pub os: Ptr<ostream>,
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
    pub unsafe fn single_value(&self) -> optional_2<usize> {
        if self.modulus_log_2 == Self::MAX_MODULUS_LOG2 {
            return optional_2::from_value_2(self.value);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }
}

#[inline]
pub unsafe fn add(a: Ptr<ResidueClass>, b: Ptr<ResidueClass>) -> ResidueClass {
    ResidueClass::new(a.value.wrapping_add(b.value), a.modulus_log_2.min(b.modulus_log_2))
}

/// Reasoning for the choice of the new modulus:
/// {x+k2^a | k \in Z} * {y+l2^b | l \in Z}
/// = {xy + xl2^b + yk2^a + kl2^(a+b)| k,l \in Z},
/// which is a subset of {xy + k2^c | k \in Z}
/// if 2^c is a common divisor of x2^b, y2^a and hence also of 2^(a+b) since
/// x<2^a and y<2^b.
/// So we use the gcd of x2^b and y2^a as the new modulus.
#[inline]
pub unsafe fn mul(a: Ptr<ResidueClass>, b: Ptr<ResidueClass>) -> ResidueClass {
    ResidueClass::new(
        a.value.wrapping_mul(b.value),
        a.modulus_log_2.wrapping_add(b.alignment_log2()).min(b.modulus_log_2.wrapping_add(a.alignment_log2())),
    )
}

impl ResidueClass {
    #[inline]
    pub unsafe fn add_assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.m() = add(self.p(), other);
        self.p()
    }

    #[inline]
    pub unsafe fn mul_assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.m() = mul(self.p(), other);
        self.p()
    }

    /// size_t values are modulo 2^MAX_MODULUS_LOG2, so we don't consider larger
    /// modulus.
    pub const MAX_MODULUS_LOG2: usize = 8 * size_of::<usize>();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist {
    pub queue: queue<Ptr<Block>, deque<Ptr<Block>>>,
    pub contained: UnorderedSetBlock,
}

impl Worklist {
    #[inline]
    pub unsafe fn new() -> Self { Self { queue: queue::new(), contained: UnorderedSetBlock::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.contained.destroy_3();
        self.queue.destroy_block();
    }

    #[inline]
    // DCHECK_EQ(queue.size(), contained.size());
    pub unsafe fn is_empty(&self) -> bool { self.queue.empty() }

    #[inline]
    pub unsafe fn enqueue(&self, value: Ptr<Block>) -> bool {
        if ne_hash_const_iterator::<Ptr<Block>, Ptr<Block>>(
            self.contained.find_mut_block(value.p()),
            self.contained.end_mut(),
        ) {
            return false;
        }
        self.queue.push_copy(value.p());
        self.contained.insert_copy_3(value.p());
        // DCHECK_EQ(queue.size(), contained.size());
        true
    }

    #[inline]
    pub unsafe fn dequeue(&self) -> Ptr<Block> {
        // DCHECK(!is_empty());
        let value = *self.queue.front::<64>();
        self.queue.pop_block();
        self.contained.erase_value_ptr(value.p());
        // DCHECK_EQ(queue.size(), contained.size());
        value
    }
}

impl rt::Destroy for Worklist {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist) { Worklist::destroy(&*this) }
}

pub unsafe fn transform_vector_with_transform_vector_closure(
    ret: Ptr<VectorTypePtr>,
    v: Ptr<TypeVector>,
    f: TransformVectorClosure,
) {
    *ret.m() = VectorTypePtr::new();
    let _result = rt::guard(ret);
    transform_type_ptr(v.begin(), v.end(), back_inserter(ret), f);
    core::mem::forget(_result);
}

pub unsafe fn transform_vector(ret: Ptr<VectorTypePtr>, v: Ptr<TypeVector>) {
    transform_vector_with_transform_vector_closure(ret, v, TransformVectorClosure { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformVectorClosure {
    pub _empty: u8,
}

impl TransformVectorClosure {
    #[inline]
    pub unsafe fn call(&self, x: Ptr<Type>) -> optional_2<Ptr<Type>> { optional_2::from_value_2(x) }
}

impl ContextualVariableTorqueMessages {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> Ptr<Ptr<ContextualVariableScopeTorqueMessages>> {
        CONTEXTUAL_VARIABLE_TOP_TORQUE_MESSAGES.p()
    }
}

pub unsafe fn string_literal_unquote(ret: Ptr<string>, s: Ptr<string>) {
    // DCHECK(('"' == s.front() && '"' == s.back()) || ('\'' == s.front() && '\'' == s.back()));
    rt::local!(result, stringstream);
    result.construct();
    let _result = rt::guard(result);
    let mut i: usize = 1;
    while i < s.length().wrapping_sub(1) {
        if *s.index(i) == 92 {
            i += 1;
            match *s.index(i) as u8 {
                b'n' => {
                    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'\n' as i8);
                }
                b'r' => {
                    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), 13);
                }
                b't' => {
                    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), 9);
                }
                b'\'' | b'"' | b'\\' => {
                    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *s.index(i));
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *s.index(i));
        }
        i = i.wrapping_add(1);
    }
    result.str(ret);
}

pub unsafe fn string_literal_quote(ret: Ptr<string>, s: Ptr<string>) {
    rt::local!(result, stringstream);
    result.construct();
    let _result = rt::guard(result);
    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'"' as i8);
    {
        let mut i: usize = 0;
        while i < s.length() {
            match *s.index(i) as u8 {
                b'\n' => {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\\n".p());
                }
                b'\r' => {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\\r".p());
                }
                b'\t' => {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\\t".p());
                }
                b'"' | b'\\' => {
                    print_i8(
                        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\\".p()),
                        *s.index(i),
                    );
                }
                _ => {
                    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *s.index(i));
                }
            }
            i += 1;
        }
    }
    print_i8(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'"' as i8);
    result.str(ret);
}

pub static FILE_URI_PREFIX: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"file://"));

pub const FILE_URI_PREFIX_LENGTH: i32 = (rt::len(FILE_URI_PREFIX.p()) - 1) as i32;

pub unsafe fn hex_char_to_int(c: u8) -> i32 {
    if isdigit(c as i32) != 0 {
        return c as i32 - b'0' as i32;
    }
    if isupper(c as i32) != 0 {
        return c as i32 - b'A' as i32 + 10;
    }
    rt::dcheck!(islower(c as i32) != 0);
    c as i32 - b'a' as i32 + 10
}

pub unsafe fn file_uri_decode(ret: Ptr<OptionalStringBasicString>, uri: string_view) {
    // Abort decoding of URIs that don't start with "file://".
    if uri.rfind_str(FILE_URI_PREFIX.p().cast(), usize::MAX) != 0 {
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    let path: string_view = uri.substr(FILE_URI_PREFIX_LENGTH as usize, usize::MAX);
    rt::local!(decoded, ostringstream);
    decoded.construct();
    let _decoded = rt::guard(decoded);
    let iter: __wrap_iter<Ptr<i8>> = path.begin();
    let end: __wrap_iter<Ptr<i8>> = path.end();
    while !eq_wrap_iter(iter, end) {
        'next: {
            let c = *iter.deref();
            // Normal characters are appended.
            if c as u8 != b'%' {
                print_i8(decoded.cast(), c);
                break 'next;
            }
            // If '%' is not followed by at least two hex digits, we abort.
            if distance(iter, end) <= 2 {
                *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                return;
            }
            let first = *(*iter.inc()).deref() as u8;
            let second = *(*iter.inc()).deref() as u8;
            if isxdigit(first as i32) == 0 || isxdigit(second as i32) == 0 {
                *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                return;
            }
            // An escaped hex value needs converting.
            let value = hex_char_to_int(first).wrapping_mul(16).wrapping_add(hex_char_to_int(second)) as u8;
            print_u8(decoded.cast(), value);
        }
        iter.inc();
    }
    *ret.m() = {
        rt::temp!(t, string);
        OptionalStringBasicString::from_value({
            decoded.str(t.p());
            t.live()
        })
    };
}

impl MessageBuilder {
    pub unsafe fn construct(&self, message: Ptr<string>, kind: TorqueMessageKind) {
        self.m().message = TorqueMessage::new();

        self.m().extra_messages = vector::<TorqueMessage, allocator<TorqueMessage>>::new();

        let position: optional_3<SourcePosition> = optional_3::<SourcePosition>::new();
        if ContextualVariable::<CurrentSourcePosition, SourcePosition>::has_scope() {
            position.assign_value_source_position(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get());
        }
        self.message.assign_move(Ptr::to(
            &mut rt::scoped(TorqueMessage { message: string::new_copy(message), position, kind }).0,
        ));
        if ContextualVariable::<CurrentScope, Ptr<Scope>>::has_scope() {
            // Traverse the parent scopes to find one that was created to represent a
            // specialization of something generic. If we find one, then log it and
            // continue walking the scope tree of the code that requested that
            // specialization. This allows us to collect the stack of locations that
            // caused a specialization.
            let mut scope = *ContextualVariable::<CurrentScope, Ptr<Scope>>::get();
            while !scope.is_null() {
                rt::scoped!(
                    SpecializationRequester,
                    requester = SpecializationRequester::new_copy(scope.get_specialization_requester())
                );
                if !requester.is_none() {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, TorqueMessage);
                        self.extra_messages.push_back_move_5({
                            {
                                let v = t_2.p();
                                add_string(
                                    v.message.p(),
                                    {
                                        add_str_copy(t.p(), c"Note: in specialization ".p(), requester.name.p());
                                        t.live()
                                    },
                                    c" requested here".p(),
                                );

                                v.m().position = optional_3::from_value_4(requester.position.p());
                                v.m().kind = kind;
                            }
                            t_2.live()
                        });
                    }
                    scope = requester.scope;
                } else {
                    scope = scope.parent_scope();
                }
            }
        }
    }

    pub unsafe fn report(&self) {
        ContextualVariableTorqueMessages::get().push_back_copy_6(self.message.p());
        for message in rt::each(self.extra_messages.begin().__i, self.extra_messages.end().__i) {
            ContextualVariableTorqueMessages::get().push_back_copy_6(message);
        }
    }

    pub unsafe fn throw(&self) {
        let thrown = rt::exception::<TorqueAbortCompilation>();
        rt::throw_plain(thrown, &[rt::Kind(c"N2v88internal6torque22TorqueAbortCompilationE", 0)]);
        return rt::nothing();
    }
}

pub unsafe fn contains_underscore(s: string_view) -> bool {
    if s.empty() {
        return false;
    }
    s.find_str(c"_".p(), 0) != usize::MAX
}

pub unsafe fn contains_upper_case(s: Ptr<string>) -> bool {
    if s.empty() {
        return false;
    }
    any_of_3::<__wrap_iter<Ptr<i8>>, _>(s.begin(), s.end(), ContainsUpperCaseClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsUpperCaseClosure {
    pub _empty: u8,
}

impl ContainsUpperCaseClosure {
    #[inline]
    pub unsafe fn call(&self, c: i8) -> i32 { isupper(c as i32) }
}

/// Torque has some namespace constants that are used like language level
/// keywords, e.g.: 'True', 'Undefined', etc.
/// These do not need to follow the default naming convention for constants.
pub unsafe fn is_keyword_like_name(s: string_view) -> bool {
    find_str(begin::<Ptr<i8>, 7>(KEYWORD_LIKE_CONSTANTS.p()), end::<Ptr<i8>, 7>(KEYWORD_LIKE_CONSTANTS.p()), s.p())
        != end::<Ptr<i8>, 7>(KEYWORD_LIKE_CONSTANTS.p())
}

pub static KEYWORD_LIKE_CONSTANTS: rt::Const<[Ptr<i8>; 7]> = rt::Const::new([
    Ptr::new(c"True".as_ptr()),
    Ptr::new(c"False".as_ptr()),
    Ptr::new(c"TheHole".as_ptr()),
    Ptr::new(c"TdzHole".as_ptr()),
    Ptr::new(c"PromiseHole".as_ptr()),
    Ptr::new(c"Null".as_ptr()),
    Ptr::new(c"Undefined".as_ptr()),
]);

/// Untagged/MachineTypes like 'int32', 'intptr' etc. follow a 'all-lowercase'
/// naming convention and are those exempt from the normal type convention.
pub unsafe fn is_machine_type(s: Ptr<string>) -> bool {
    find_str(begin::<Ptr<i8>, 23>(MACHINE_TYPES.p()), end::<Ptr<i8>, 23>(MACHINE_TYPES.p()), s)
        != end::<Ptr<i8>, 23>(MACHINE_TYPES.p())
}

pub static MACHINE_TYPES: rt::Const<[Ptr<i8>; 23]> = rt::Const::new([
    Ptr::new(c"void".as_ptr()),
    Ptr::new(c"never".as_ptr()),
    Ptr::new(c"int8".as_ptr()),
    Ptr::new(c"uint8".as_ptr()),
    Ptr::new(c"int16".as_ptr()),
    Ptr::new(c"uint16".as_ptr()),
    Ptr::new(c"int31".as_ptr()),
    Ptr::new(c"uint31".as_ptr()),
    Ptr::new(c"int32".as_ptr()),
    Ptr::new(c"uint32".as_ptr()),
    Ptr::new(c"int64".as_ptr()),
    Ptr::new(c"uint64".as_ptr()),
    Ptr::new(c"intptr".as_ptr()),
    Ptr::new(c"uintptr".as_ptr()),
    Ptr::new(c"float16_raw_bits".as_ptr()),
    Ptr::new(c"float32".as_ptr()),
    Ptr::new(c"float64".as_ptr()),
    Ptr::new(c"float64_or_undefined_or_hole".as_ptr()),
    Ptr::new(c"bool".as_ptr()),
    Ptr::new(c"string".as_ptr()),
    Ptr::new(c"bint".as_ptr()),
    Ptr::new(c"char8".as_ptr()),
    Ptr::new(c"char16".as_ptr()),
]);

pub unsafe fn is_lower_camel_case(s: string_view) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.index(0) as u8 == b'_' {
        start = 1;
    }
    islower(*s.index(start) as i32) != 0 && !contains_underscore(s.substr(start, usize::MAX))
}

pub unsafe fn is_upper_camel_case(s: string_view) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.index(0) as u8 == b'_' {
        start = 1;
    }
    isupper(*s.index(start) as i32) != 0
}

pub unsafe fn is_snake_case(s: Ptr<string>) -> bool {
    if s.empty() {
        return false;
    }
    !contains_upper_case(s)
}

pub unsafe fn is_valid_namespace_const_name(s: string_view) -> bool {
    if s.empty() {
        return false;
    }
    if is_keyword_like_name(s) {
        return true;
    }
    *s.index(0) as u8 == b'k' && is_upper_camel_case(s.substr(1, usize::MAX))
}

pub unsafe fn is_valid_type_name(s: Ptr<string>) -> bool {
    if s.empty() {
        return false;
    }
    if is_machine_type(s) {
        return true;
    }
    is_upper_camel_case(s.to_basic_string_view())
}

pub unsafe fn capify_string_with_underscores(ret: Ptr<string>, camellified_string: Ptr<string>) {
    // Special case: JSAbc yields JS_ABC, not JSABC, for any Abc.
    let js_position: usize = camellified_string.find_str(c"JS".p(), 0);
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    let mut previous_was_lower_or_digit = false;
    let mut index: usize = 0;
    while index < camellified_string.size() {
        'next: {
            let current = *camellified_string.index(index);
            if (previous_was_lower_or_digit && isupper(current as i32) != 0)
                || (js_position != usize::MAX && index == js_position.wrapping_add(2))
            {
                ret.add_assign_i8(b'_' as i8);
            }
            if current as u8 == b'.' || current as u8 == b'-' {
                ret.add_assign_i8(b'_' as i8);
                previous_was_lower_or_digit = false;
                break 'next;
            }
            ret.add_assign_i8(toupper(current as i32) as i8);
            previous_was_lower_or_digit = islower(current as i32) != 0 || isdigit(current as i32) != 0;
        }
        index += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn camelify_string(ret: Ptr<string>, underscore_string: Ptr<string>) {
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    let mut word_beginning = true;
    for mut current in rt::values(underscore_string.begin().__i, underscore_string.end().__i) {
        if current as u8 == b'_' || current as u8 == b'-' {
            word_beginning = true;
            continue;
        }
        if word_beginning {
            current = toupper(current as i32) as i8;
        }
        ret.add_assign_i8(current);
        word_beginning = false;
    }
    core::mem::forget(_result);
}

pub unsafe fn snakeify_string(ret: Ptr<string>, camel_string: Ptr<string>) {
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    let mut previous_was_lower = false;
    for current in rt::values(camel_string.begin().__i, camel_string.end().__i) {
        if previous_was_lower && isupper(current as i32) != 0 {
            ret.add_assign_i8(b'_' as i8);
        }
        ret.add_assign_i8(tolower(current as i32) as i8);
        previous_was_lower = islower(current as i32) != 0;
    }
    core::mem::forget(_result);
}

pub unsafe fn dashify_string(ret: Ptr<string>, underscore_string: Ptr<string>) {
    *ret.m() = string::new_copy(underscore_string);
    let _result = rt::guard(ret);
    replace(ret.begin_mut(), ret.end_mut(), Ptr::to(&mut (b'_' as i8)), Ptr::to(&mut (b'-' as i8)));
    core::mem::forget(_result);
}

pub unsafe fn underlinify_path(ret: Ptr<string>, path: Ptr<string>) {
    replace(path.begin_mut(), path.end_mut(), Ptr::to(&mut (b'-' as i8)), Ptr::to(&mut (b'_' as i8)));
    replace(path.begin_mut(), path.end_mut(), Ptr::to(&mut (b'/' as i8)), Ptr::to(&mut (b'_' as i8)));
    replace(path.begin_mut(), path.end_mut(), Ptr::to(&mut 92), Ptr::to(&mut (b'_' as i8)));
    replace(path.begin_mut(), path.end_mut(), Ptr::to(&mut (b'.' as i8)), Ptr::to(&mut (b'_' as i8)));
    transform(path.begin_mut(), path.end_mut(), path.begin_mut(), Some(toupper));
    *ret.m() = string::new_move(path);
}

pub unsafe fn starts_with_single_underscore(str_: Ptr<string>) -> bool {
    str_.length() >= 2 && *str_.index(0) as u8 == b'_' && *str_.index(1) as u8 != b'_'
}

pub unsafe fn replace_file_contents_if_different(file_path: Ptr<string>, contents: Ptr<string>) {
    rt::local!(old_contents_stream, ifstream);
    old_contents_stream.construct_with_value(file_path.c_str(), ios_base::IN);
    let _old_contents_stream = rt::guard(old_contents_stream);
    rt::scoped!(string, old_contents = string::new());
    let mut file_exists = false;
    if rt::virtual_base::<ifstream, ios>(old_contents_stream, -3).good() {
        file_exists = true;
        let eos: istreambuf_iterator = istreambuf_iterator::new();
        old_contents.assign_move(Ptr::to(
            &mut rt::scoped(string::with_first::<istreambuf_iterator>(
                istreambuf_iterator::from_istream(old_contents_stream.cast()),
                eos,
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        old_contents_stream.close();
    }
    if !file_exists || !crate::lib::string::eq(old_contents.p(), contents) {
        rt::local!(new_contents_stream, ofstream);
        new_contents_stream.construct();
        let _new_contents_stream = rt::guard(new_contents_stream);
        new_contents_stream.open_str(file_path.c_str(), ios_base::OUT);
        print_string(new_contents_stream.cast(), contents);
        new_contents_stream.close();
    }
}

impl IfDefScope {
    pub unsafe fn construct(&self, os: Ptr<ostream>, d: Ptr<string>) {
        self.m().os = os;
        self.m().d = string::new_move(d);

        print_str(print_string(print_str(self.os, c"#ifdef ".p()), self.d.p()), c"\n".p());
    }

    pub unsafe fn destroy(&self) {
        print_str(print_string(print_str(self.os, c"#endif  // ".p()), self.d.p()), c"\n".p());
        self.d.destroy();
    }
}

impl NamespaceScope {
    pub unsafe fn construct(&self, os: Ptr<ostream>, namespaces: initializer_list<string>) {
        self.m().os = os;
        self.m().d = vector::from_initializer_list_initializer_list_2(namespaces);

        for s in rt::each(self.d.begin_mut().__i, self.d.end_mut().__i) {
            print_str(print_string(print_str(self.os, c"namespace ".p()), s), c" {\n".p());
        }
    }

    pub unsafe fn destroy(&self) {
        let range: iterator_range<reverse_iterator<__wrap_iter<Ptr<string>>>> = reversed(self.d.p());
        let begin: reverse_iterator<__wrap_iter<Ptr<string>>> = range.begin_2();
        let end: reverse_iterator<__wrap_iter<Ptr<string>>> = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let ns: Ptr<string> = begin.deref();
            print_str(print_string(print_str(self.os, c"}  // namespace ".p()), ns), c"\n".p());
            begin.inc();
        }
        self.d.destroy_4();
    }
}

impl IncludeGuardScope {
    pub unsafe fn construct(&self, os: Ptr<ostream>, file_name: Ptr<string>) {
        self.m().os = os;
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                self.d.p(),
                {
                    add_str(t_2.p(), c"V8_GEN_TORQUE_GENERATED_".p(), {
                        capify_string_with_underscores(t.p(), file_name);
                        t.live()
                    });
                    t_2.live()
                },
                c"_".p(),
            );
        }

        print_str(print_string(print_str(self.os, c"#ifndef ".p()), self.d.p()), c"\n".p());
        print_str(print_string(print_str(self.os, c"#define ".p()), self.d.p()), c"\n\n".p());
    }

    pub unsafe fn destroy(&self) {
        print_str(print_string(print_str(self.os, c"#endif  // ".p()), self.d.p()), c"\n".p());
        self.d.destroy();
    }
}

impl IncludeObjectMacrosScope {
    pub unsafe fn construct(&self, os: Ptr<ostream>) {
        self.m().os = os;
        print_str(self.os, c"\n// Has to be the last include (doesn't have include guards):\n#include \"src/objects/object-macros.h\"\n".p());
    }

    pub unsafe fn destroy(&self) { print_str(self.os, c"\n#include \"src/objects/object-macros-undef.h\"\n".p()); }
}

impl ResidueClass {
    /// 2^alignment_log2() is the larget power of 2 that divides all elements of the
    /// congruence class.
    pub unsafe fn alignment_log2(&self) -> usize {
        if self.value == 0 {
            return self.modulus_log_2;
        }
        count_trailing_zeros(self.value) as usize
    }
}

pub unsafe fn print_residue_class(os: Ptr<ostream>, a: Ptr<ResidueClass>) -> Ptr<ostream> {
    if a.single_value().has_value() {
        return os.shl_usize(*(*Ptr::to(&mut a.single_value())).deref_move());
    }
    print_str(
        print_str(print_str(os, c"[".p()).shl_usize(a.value), c" mod 2^".p()).shl_usize(a.modulus_log_2),
        c"]".p(),
    )
}

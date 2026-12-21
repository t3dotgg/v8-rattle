// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/any.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, dispose_33};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{CreateNode, DeleteNode, ListElementOfImplCorpusType, __list_imp, __list_node, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{DestroyAt, allocator};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tuple::{
    ConstructCopyUsize, ConstructMoveUsize, Destroy_2, Destroy_3, NewCopyUsize, NewMoveUsize, TupleArray,
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleImplUsize_2, TupleList, TupleListList,
    TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple,
    TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, __tuple_impl_3, tuple, tuple_13, tuple_1_2,
    tuple_1_3, tuple_1_4, tuple_4,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{IN_PLACE, exchange, in_place_t, in_place_type_t, pair};
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, Destroy, DestroyClosure,
    GenericConstructClosure, New, TraitsElementOfImplCorpusType, TraitsI8U16, TraitsI8U8, TraitsString, UnionAvailable,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8,
    UnionI8VariantU16, UnionI8VariantU8, VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16,
    VariantI8TupleU8, VariantNumType, VariantVariant, VisitAlt, VisitAltAt, VisitAltAtCopyableAny, VisitationBase,
    __base, __copy_assignment, __copy_constructor, __dtor, __move_constructor, __traits, __traits_2, __traits_3,
    variant, variant_2, variant_3,
};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32Set, TupleI32VectorI32, TupleI8, TupleModule,
    TupleModuleGraphSpec, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant, TupleWasmOpcode,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    TYPE_ID_ARRAY_TYPE, TYPE_ID_AST_NODE, TYPE_ID_AST_NODE_TUPLE, TYPE_ID_BOOL, TYPE_ID_BOOL_TUPLE,
    TYPE_ID_COPYABLE_ANY, TYPE_ID_COPYABLE_ANY_LIST, TYPE_ID_COPYABLE_ANY_LIST_TUPLE, TYPE_ID_COPYABLE_ANY_TUPLE,
    TYPE_ID_COPYABLE_ANY_TUPLE_2, TYPE_ID_COPYABLE_ANY_TUPLE_3, TYPE_ID_COPYABLE_ANY_TUPLE_4,
    TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE, TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE_2, TYPE_ID_COPYABLE_ANY_VARIANT,
    TYPE_ID_COPYABLE_ANY_VARIANT_2, TYPE_ID_DEFAULT_EXPORT_KIND, TYPE_ID_DRIVER_ACTION_KIND,
    TYPE_ID_DRIVER_ACTION_SPEC, TYPE_ID_DRIVER_ACTION_SPEC_VECTOR, TYPE_ID_EDGE_KIND, TYPE_ID_EDGE_SPEC,
    TYPE_ID_EDGE_SPEC_VECTOR, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE, TYPE_ID_F64, TYPE_ID_F64_TUPLE, TYPE_ID_FIELD_TYPE,
    TYPE_ID_FIELD_TYPE_VECTOR, TYPE_ID_FLAG, TYPE_ID_FLAGS, TYPE_ID_FLAG_TUPLE, TYPE_ID_FLAG_VARIANT, TYPE_ID_FLOAT32,
    TYPE_ID_FUNCTION_TYPE, TYPE_ID_FUNCTION_TYPE_VARIANT, TYPE_ID_FUZZ_BINOP_OP, TYPE_ID_FUZZ_BINOP_OP_VECTOR,
    TYPE_ID_FUZZ_EXT_MUL_PAIRWISE_TREE, TYPE_ID_GENERIC_KIND, TYPE_ID_GENERIC_KIND_VARIANT, TYPE_ID_I32,
    TYPE_ID_I32_ARRAY, TYPE_ID_I32_ARRAY_TUPLE, TYPE_ID_I32_LIST, TYPE_ID_I32_LIST_TUPLE, TYPE_ID_I32_SET,
    TYPE_ID_I32_SET_TUPLE, TYPE_ID_I32_TUPLE, TYPE_ID_I32_TUPLE_2, TYPE_ID_I32_TUPLE_3, TYPE_ID_I32_TUPLE_4,
    TYPE_ID_I32_VECTOR, TYPE_ID_I32_VECTOR_TUPLE, TYPE_ID_I8, TYPE_ID_I8_LIST_TUPLE, TYPE_ID_I8_LIST_VARIANT,
    TYPE_ID_I8_TUPLE_TUPLE, TYPE_ID_I8_TUPLE_VARIANT, TYPE_ID_I8_VARIANT, TYPE_ID_LIST, TYPE_ID_MODULE,
    TYPE_ID_MODULE_GRAPH_SPEC, TYPE_ID_MODULE_GRAPH_SPEC_TUPLE, TYPE_ID_MODULE_TUPLE, TYPE_ID_MODULE_VECTOR,
    TYPE_ID_NULLABILITY, TYPE_ID_NUM_TYPE, TYPE_ID_NUM_TYPE_VARIANT, TYPE_ID_OP_KIND, TYPE_ID_RECURSION_GROUP,
    TYPE_ID_RECURSION_GROUP_VECTOR, TYPE_ID_REF_TYPE, TYPE_ID_REGEXP_DFA_EDGE, TYPE_ID_SHARED_FLAG, TYPE_ID_SIMD128,
    TYPE_ID_SIMD128_ARRAY, TYPE_ID_SIMD128_ARRAY_2, TYPE_ID_SIMD128_ARRAY_3, TYPE_ID_SIMD128_TUPLE,
    TYPE_ID_SOURCE_MODULE_SPEC, TYPE_ID_SOURCE_MODULE_SPEC_VECTOR, TYPE_ID_STMT_SPEC, TYPE_ID_STMT_SPEC_VECTOR,
    TYPE_ID_STRING_BASIC_STRING, TYPE_ID_STRING_LIST, TYPE_ID_STRING_MAP, TYPE_ID_STRING_PAIR, TYPE_ID_STRING_TUPLE,
    TYPE_ID_STRING_TUPLE_2, TYPE_ID_STRING_TUPLE_3, TYPE_ID_STRING_TUPLE_4, TYPE_ID_STRING_TUPLE_5,
    TYPE_ID_STRING_TUPLE_LIST, TYPE_ID_STRUCT_TYPE, TYPE_ID_SUB_TYPE, TYPE_ID_SUB_TYPE_VECTOR,
    TYPE_ID_SYNTHETIC_MODULE_KIND, TYPE_ID_SYNTHETIC_MODULE_KIND_VECTOR, TYPE_ID_THEN_EXPORT_SPEC,
    TYPE_ID_THEN_SETTLE_KIND, TYPE_ID_TUPLE_LIST, TYPE_ID_TUPLE_VARIANT_LIST, TYPE_ID_TUPLE_VARIANT_LIST_2,
    TYPE_ID_TUPLE_VARIANT_VARIANT, TYPE_ID_U16, TYPE_ID_U16_VECTOR, TYPE_ID_U32, TYPE_ID_U32_TUPLE, TYPE_ID_U8,
    TYPE_ID_U8_ARRAY, TYPE_ID_U8_LIST, TYPE_ID_U8_LIST_TUPLE, TYPE_ID_U8_TUPLE, TYPE_ID_U8_TUPLE_LIST,
    TYPE_ID_U8_TUPLE_LIST_2, TYPE_ID_U8_TUPLE_TUPLE, TYPE_ID_U8_VECTOR, TYPE_ID_VALUE, TYPE_ID_VALUE_DOMAIN,
    TYPE_ID_VALUE_TYPE, TYPE_ID_VALUE_VECTOR, TYPE_ID_VAL_TYPE, TYPE_ID_VAL_TYPE_VECTOR, TYPE_ID_VARIANT_LIST,
    TYPE_ID_VARIANT_TUPLE, TYPE_ID_WASM_OPCODE, TYPE_ID_WASM_OPCODE_TUPLE, TYPE_ID_WASM_OPCODE_TUPLE_2,
    TYPE_ID_WASM_OPCODE_TUPLE_3, TYPE_ID_WASM_OPCODE_TUPLE_4, TYPE_ID_WASM_OPCODE_TUPLE_5, TYPE_ID_WASM_OPCODE_TUPLE_6,
    TYPE_ID_WRAPPER_KIND,
};
use rt::{Place as _, Ptr, Text as _};

/// Base class for both implementations of Any below, and should not be used
/// directly. The caller to the constructor decides if they want a copy operation
/// or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBase {
    pub vtable: Ptr<AnyBaseVTable>,
    pub value: Ptr<rt::c_void>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBaseVTable {
    pub type_id: Ptr<rt::c_void>,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
    pub copy: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
}

impl AnyBase {
    #[inline]
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, p2: false_type, value: Ptr<T>) -> Self
    where
        T: VTable,
    {
        Self { vtable: <T as VTable>::value().p(), value: value.cast() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type<T: Copy>(p1: in_place_t, p2: false_type, value: Ptr<T>) -> Self
    where
        T: VTable_2,
    {
        Self { vtable: <T as VTable_2>::value().p(), value: value.cast() }
    }

    #[inline]
    pub unsafe fn has<T: Copy>(&self) -> bool
    where
        T: TypeId,
    {
        self.has_value() && self.vtable.type_id == *<T as TypeId>::value().p()
    }

    #[inline]
    pub unsafe fn get_as_mut<T: Copy>(&self) -> Ptr<T>
    where
        T: TypeId,
    {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                60,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has::<T>() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                61,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn get_as<T: Copy>(&self) -> Ptr<T>
    where
        T: TypeId,
    {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                67,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has::<T>() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                68,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn destroy_impl<T: Copy>(p: Ptr<rt::c_void>) {
        if !p.cast::<T>().is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_list<T: Copy, U: Copy>(p: Ptr<rt::c_void>)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, U>,
    {
        if !p.cast::<list<T, allocator<T>>>().is_null() {
            p.cast::<list<T, allocator<T>>>().destroy::<U>();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy>(p: Ptr<rt::c_void>)
    where
        TupleImplUsize_2<T, U, V, W>: Destroy_3,
    {
        if !p.cast::<tuple_4<T, U, V, W>>().is_null() {
            p.cast::<tuple_4<T, U, V, W>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple<T: Copy, U: Copy, V: Copy>(p: Ptr<rt::c_void>)
    where
        __tuple_impl_3<T, U, V>: Destroy_2,
    {
        if !p.cast::<tuple<T, U, V>>().is_null() {
            p.cast::<tuple<T, U, V>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_list_tuple<T: Copy>(p: Ptr<rt::c_void>)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if !p.cast::<TupleList<list<T, allocator<T>>>>().is_null() {
            p.cast::<TupleList<list<T, allocator<T>>>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_list_tuple_2<T: Copy>(p: Ptr<rt::c_void>)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if !p.cast::<TupleListList<list<T, allocator<T>>>>().is_null() {
            p.cast::<TupleListList<list<T, allocator<T>>>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant<T: Copy, U: Copy>(p: Ptr<rt::c_void>)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: Destroy,
    {
        if !p.cast::<variant<T, __copy_constructor<T, U>>>().is_null() {
            p.cast::<variant<T, __copy_constructor<T, U>>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant_2<T: Copy, U: Copy, V: Copy, W: Copy>(p: Ptr<rt::c_void>)
    where
        VisitationBase:
            VisitAlt<__traits_3<T, U, V>, W, DestroyClosure<__traits_3<T, U, V>>, Ptr<__dtor<__traits_3<T, U, V>, W>>>,
        __base<W>: Destroy,
    {
        if !p
            .cast::<variant_2<8, __copy_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>>()
            .is_null()
        {
            p.cast::<variant_2<8, __copy_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>>(
            )
            .destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_vector_2<T: Copy>(p: Ptr<rt::c_void>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        if !p.cast::<vector<T, allocator<T>>>().is_null() {
            p.cast::<vector<T, allocator<T>>>().destroy_2();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_vector<T: Copy>(p: Ptr<rt::c_void>) {
        if !p.cast::<vector<T, allocator<T>>>().is_null() {
            p.cast::<vector<T, allocator<T>>>().destroy();
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn copy_impl<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), *p.cast::<T>()).cast()
    }

    #[inline]
    pub unsafe fn copy_impl_list<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        let p_2 = rt::operator_new(size_of::<list<T, allocator<T>>>()).cast::<list<T, allocator<T>>>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    #[inline]
    pub unsafe fn copy_impl_tuple<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        rt::new_at(
            rt::operator_new(size_of::<T>()).cast::<T>(),
            <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(p.cast()),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_2<T: Copy, U: Copy, V: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        rt::new_at(
            rt::operator_new(size_of::<tuple<T, U, V>>()).cast::<tuple<T, U, V>>(),
            tuple::<T, U, V>::new_copy(p.cast()),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_3<T: Copy, U: Copy, V: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        __tuple_impl_3<T, U, V>: ConstructCopyUsize,
    {
        let p_2 = rt::operator_new(size_of::<tuple<T, U, V>>()).cast::<tuple<T, U, V>>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    #[inline]
    pub unsafe fn copy_impl_list_tuple<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        let p_2 =
            rt::operator_new(size_of::<TupleList<list<T, allocator<T>>>>()).cast::<TupleList<list<T, allocator<T>>>>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    #[inline]
    pub unsafe fn copy_impl_list_tuple_2<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        let p_2 = rt::operator_new(size_of::<TupleListList<list<T, allocator<T>>>>())
            .cast::<TupleListList<list<T, allocator<T>>>>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    #[inline]
    pub unsafe fn copy_impl_variant<T: Copy, U: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAtCopyableAny<T, U, GenericConstructClosure<T, Ptr<__copy_constructor<T, U>>, U>>,
    {
        let p_2 = rt::operator_new(size_of::<variant<T, __copy_constructor<T, U>>>())
            .cast::<variant<T, __copy_constructor<T, U>>>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    #[inline]
    pub unsafe fn copy_impl_vector<T: Copy>(p: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        rt::new_at(
            rt::operator_new(size_of::<vector<T, allocator<T>>>()).cast::<vector<T, allocator<T>>>(),
            vector::<T, allocator<T>>::new_copy(p.cast()),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn with_in_place_t_flag(p1: in_place_t, p2: false_type, value: Ptr<Flag>) -> Self {
        Self { vtable: V_TABLE_FLAG.p(), value: value.cast() }
    }
}

pub static V_TABLE_COPYABLE_ANY_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple_2),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple_2),
});

pub static V_TABLE_F64: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_f64),
    copy: Some(AnyBase::copy_impl_plain_f64),
});

pub static V_TABLE_I8_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_LIST_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8_list_tuple),
    copy: Some(AnyBase::copy_impl_plain_i8_list_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_5),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_5),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_7),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_7),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_3),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_3),
});

pub static V_TABLE_I32_VECTOR_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_vector_tuple),
    copy: Some(AnyBase::copy_impl_plain_i32_vector_tuple),
});

pub static V_TABLE_STRING_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_2),
    copy: Some(AnyBase::copy_impl_plain_string_tuple_2),
});

pub static V_TABLE_U8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8),
    copy: Some(AnyBase::copy_impl_plain_u8),
});

pub static V_TABLE_TUPLE_VARIANT_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_tuple_variant_variant),
    copy: Some(AnyBase::copy_impl_plain_tuple_variant_variant),
});

pub static V_TABLE_I32_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple),
    copy: Some(AnyBase::copy_impl_plain_i32_tuple),
});

pub static V_TABLE_I8_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8_variant),
    copy: Some(AnyBase::copy_impl_plain_i8_variant),
});

pub static V_TABLE_I32_ARRAY_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_array_tuple),
    copy: Some(AnyBase::copy_impl_plain_i32_array_tuple),
});

pub static V_TABLE_U8_TUPLE_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_tuple_list_2),
    copy: Some(AnyBase::copy_impl_plain_u8_tuple_list_2),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple_tuple_2),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple_tuple_2),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple_3),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple_3),
});

pub static V_TABLE_I8_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8_tuple_tuple),
    copy: Some(AnyBase::copy_impl_plain_i8_tuple_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type),
});

pub static V_TABLE_U8_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_LIST_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_list_tuple),
    copy: Some(AnyBase::copy_impl_plain_u8_list_tuple),
});

pub static V_TABLE_STRING_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_list),
    copy: Some(AnyBase::copy_impl_plain_string_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_10),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_10),
});

pub static V_TABLE_I8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8),
    copy: Some(AnyBase::copy_impl_plain_i8),
});

pub static V_TABLE_AST_NODE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_AST_NODE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_ast_node),
    copy: Some(AnyBase::copy_impl_plain_ast_node),
});

pub static V_TABLE_TUPLE_VARIANT_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_tuple_variant_list),
    copy: Some(AnyBase::copy_impl_plain_tuple_variant_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_11),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_11),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_list),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_list),
});

pub static V_TABLE_COPYABLE_ANY_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_list),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_list),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple_4),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple_4),
});

pub static V_TABLE_I32_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_2),
    copy: Some(AnyBase::copy_impl_plain_i32_tuple_2),
});

pub static V_TABLE_COPYABLE_ANY_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_variant),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_variant),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_5),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_5),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_7),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_7),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_6),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_6),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant_4),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant_4),
});

pub static V_TABLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_list),
    copy: Some(AnyBase::copy_impl_plain_list),
});

pub static V_TABLE_U32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u32),
    copy: Some(AnyBase::copy_impl_plain_u32),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant_5),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant_5),
});

pub static V_TABLE_STRING_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple),
    copy: Some(AnyBase::copy_impl_plain_string_tuple),
});

pub static V_TABLE_I32_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_4),
    copy: Some(AnyBase::copy_impl_plain_i32_tuple_4),
});

pub static V_TABLE_STRING_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_list),
    copy: Some(AnyBase::copy_impl_plain_string_tuple_list),
});

pub static V_TABLE_I32_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_list),
    copy: Some(AnyBase::copy_impl_plain_i32_list),
});

pub static V_TABLE_I32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32),
    copy: Some(AnyBase::copy_impl_plain_i32),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_tuple),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_tuple),
});

pub static V_TABLE_U8_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_tuple_list),
    copy: Some(AnyBase::copy_impl_plain_u8_tuple_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_2),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_2),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_list_2),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_list_2),
});

pub static V_TABLE_U32_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u32_tuple),
    copy: Some(AnyBase::copy_impl_plain_u32_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_6),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_6),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_list),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_list),
});

pub static V_TABLE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VARIANT_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_variant_tuple),
    copy: Some(AnyBase::copy_impl_plain_variant_tuple),
});

pub static V_TABLE_BOOL: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_bool),
    copy: Some(AnyBase::copy_impl_plain_bool),
});

pub static V_TABLE_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_tuple_list),
    copy: Some(AnyBase::copy_impl_plain_tuple_list),
});

pub static V_TABLE_U8_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_tuple_tuple),
    copy: Some(AnyBase::copy_impl_plain_u8_tuple_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_9),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_9),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_8),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_8),
    });

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_BASIC_STRING.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_basic_string),
    copy: Some(AnyBase::copy_impl_plain_string_basic_string),
});

pub static V_TABLE_COPYABLE_ANY_VARIANT_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_VARIANT_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_variant_2),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_variant_2),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_9),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_9),
});

pub static V_TABLE_FLAG_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_flag_tuple),
    copy: Some(AnyBase::copy_impl_plain_flag_tuple),
});

pub static V_TABLE_STRING_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_5.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_5),
    copy: Some(AnyBase::copy_impl_plain_string_tuple_3),
});

pub static V_TABLE_U8_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_ARRAY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_array),
    copy: Some(AnyBase::copy_impl_plain_u8_array),
});

pub static V_TABLE_TUPLE_VARIANT_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_LIST_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_tuple_variant_list_2),
    copy: Some(AnyBase::copy_impl_plain_tuple_variant_list_2),
});

pub static V_TABLE_REGEXP_DFA_EDGE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_REGEXP_DFA_EDGE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_regexp_dfa_edge),
    copy: Some(AnyBase::copy_impl_plain_regexp_dfa_edge),
});

pub static V_TABLE_FLAG: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_flag),
    copy: Some(AnyBase::copy_impl_plain_flag),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_4),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_4),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_4),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_4),
});

pub static V_TABLE_I8_TUPLE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8_tuple_variant),
    copy: Some(AnyBase::copy_impl_plain_i8_tuple_variant),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant_2),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant_2),
});

pub static V_TABLE_BOOL_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_bool_tuple),
    copy: Some(AnyBase::copy_impl_plain_bool_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_2),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_2),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant),
});

pub static V_TABLE_U8_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_tuple),
    copy: Some(AnyBase::copy_impl_plain_u8_tuple),
});

pub static V_TABLE_U16: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u16),
    copy: Some(AnyBase::copy_impl_plain_u16),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_3),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_variant_3),
    });

pub static V_TABLE_I32_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_LIST_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_list_tuple),
    copy: Some(AnyBase::copy_impl_plain_i32_list_tuple),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple),
});

pub static V_TABLE_U8_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_list),
    copy: Some(AnyBase::copy_impl_plain_u8_list),
});

pub static V_TABLE_COPYABLE_ANY_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_LIST_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_list_tuple),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_list_tuple),
});

pub static V_TABLE_I8_LIST_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_LIST_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8_list_variant),
    copy: Some(AnyBase::copy_impl_plain_i8_list_variant),
});

pub static V_TABLE_U16_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u16_vector),
    copy: Some(AnyBase::copy_impl_plain_u16_vector),
});

pub static V_TABLE_I32_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_vector),
    copy: Some(AnyBase::copy_impl_plain_i32_vector),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE.p().cast(),
        destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant_tuple),
        copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant_tuple),
    });

pub static V_TABLE_FLAG_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_flag_variant),
    copy: Some(AnyBase::copy_impl_plain_flag_variant),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple_8),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple_8),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_tuple),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_tuple),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any_tuple_tuple),
    copy: Some(AnyBase::copy_impl_plain_copyable_any_tuple_tuple),
});

pub static V_TABLE_COPYABLE_ANY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_copyable_any),
    copy: Some(AnyBase::copy_impl_plain_copyable_any),
});

pub static V_TABLE_I32_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_array),
    copy: Some(AnyBase::copy_impl_plain_i32_array),
});

pub static V_TABLE_F64_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_f64_tuple),
    copy: Some(AnyBase::copy_impl_plain_f64_tuple),
});

pub static V_TABLE_VARIANT_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VARIANT_LIST.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_variant_list),
    copy: Some(AnyBase::copy_impl_plain_variant_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_element_of_impl_corpus_type_variant_3),
    copy: Some(AnyBase::copy_impl_plain_element_of_impl_corpus_type_variant_3),
});

pub static V_TABLE_AST_NODE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_AST_NODE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_ast_node_tuple),
    copy: Some(AnyBase::copy_impl_plain_ast_node_tuple),
});

pub static V_TABLE_I32_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_3),
    copy: Some(AnyBase::copy_impl_plain_i32_tuple_3),
});

pub static V_TABLE_U8_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_vector),
    copy: Some(AnyBase::copy_impl_plain_u8_vector),
});

impl AnyBase {
    #[inline]
    pub unsafe fn with_in_place_t_false_type_flag(p1: in_place_t, p2: false_type, value: Ptr<Flag>) -> Self {
        Self { vtable: V_TABLE_FLAG_2.p(), value: value.cast() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_generic_kind(
        p1: in_place_t,
        p2: false_type,
        value: Ptr<GenericKind>,
    ) -> Self {
        Self { vtable: V_TABLE_GENERIC_KIND.p(), value: value.cast() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_wasm_opcode(
        p1: in_place_t,
        p2: false_type,
        value: Ptr<WasmOpcode>,
    ) -> Self {
        Self { vtable: V_TABLE_WASM_OPCODE.p(), value: value.cast() }
    }
}

pub static V_TABLE_STRING_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_4),
    copy: None,
});

pub static V_TABLE_F64_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_f64),
    copy: None,
});

pub static V_TABLE_STMT_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STMT_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_stmt_spec),
    copy: None,
});

pub static V_TABLE_VALUE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_value),
    copy: None,
});

pub static V_TABLE_I32_VECTOR_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_vector_tuple),
    copy: None,
});

pub static V_TABLE_GENERIC_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_GENERIC_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_generic_kind),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_2),
    copy: None,
});

pub static V_TABLE_U8_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8),
    copy: None,
});

pub static V_TABLE_WRAPPER_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WRAPPER_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wrapper_kind),
    copy: None,
});

pub static V_TABLE_VAL_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VAL_TYPE_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_val_type_vector),
    copy: None,
});

pub static V_TABLE_SYNTHETIC_MODULE_KIND_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SYNTHETIC_MODULE_KIND_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_synthetic_module_kind_vector),
    copy: None,
});

pub static V_TABLE_STMT_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STMT_SPEC_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_stmt_spec_vector),
    copy: None,
});

pub static V_TABLE_EDGE_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_edge_spec),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_SPEC_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_driver_action_spec_vector),
    copy: None,
});

pub static V_TABLE_I8_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i8),
    copy: None,
});

pub static V_TABLE_DEFAULT_EXPORT_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DEFAULT_EXPORT_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_default_export_kind),
    copy: None,
});

pub static V_TABLE_STRING_MAP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_MAP.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_map),
    copy: None,
});

pub static V_TABLE_MODULE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_module_vector),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_5.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple_5),
    copy: None,
});

pub static V_TABLE_VALUE_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_value_type),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_2),
    copy: None,
});

pub static V_TABLE_MODULE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_module_tuple),
    copy: None,
});

pub static V_TABLE_THEN_SETTLE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_THEN_SETTLE_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_then_settle_kind),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple_4),
    copy: None,
});

pub static V_TABLE_REF_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_REF_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_ref_type),
    copy: None,
});

pub static V_TABLE_SYNTHETIC_MODULE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SYNTHETIC_MODULE_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_synthetic_module_kind),
    copy: None,
});

pub static V_TABLE_FUNCTION_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUNCTION_TYPE_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_function_type_variant),
    copy: None,
});

pub static V_TABLE_U32_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u32),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_simd128_array_3),
    copy: None,
});

pub static V_TABLE_SIMD128_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_simd128_tuple),
    copy: None,
});

pub static V_TABLE_FUZZ_BINOP_OP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_BINOP_OP.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_fuzz_binop_op),
    copy: None,
});

pub static V_TABLE_MODULE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_module),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_4.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_4),
    copy: None,
});

pub static V_TABLE_RECURSION_GROUP_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_RECURSION_GROUP_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_recursion_group_vector),
    copy: None,
});

pub static V_TABLE_VALUE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_value_vector),
    copy: None,
});

pub static V_TABLE_FUNCTION_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUNCTION_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_function_type),
    copy: None,
});

pub static V_TABLE_THEN_EXPORT_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_THEN_EXPORT_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_then_export_spec),
    copy: None,
});

pub static V_TABLE_FIELD_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FIELD_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_field_type),
    copy: None,
});

pub static V_TABLE_SIMD128: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_simd128),
    copy: None,
});

pub static V_TABLE_I32_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_driver_action_spec),
    copy: None,
});

pub static V_TABLE_NUM_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NUM_TYPE_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_num_type_variant),
    copy: None,
});

pub static V_TABLE_FLAGS: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAGS.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_flags),
    copy: None,
});

pub static V_TABLE_GENERIC_KIND_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_GENERIC_KIND_VARIANT.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_generic_kind_variant),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_3),
    copy: None,
});

pub static V_TABLE_FIELD_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FIELD_TYPE_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_field_type_vector),
    copy: None,
});

pub static V_TABLE_FLOAT32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLOAT32.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_float32),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple_3),
    copy: None,
});

pub static V_TABLE_ARRAY_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ARRAY_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_array_type),
    copy: None,
});

pub static V_TABLE_BOOL_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_bool),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_simd128_array),
    copy: None,
});

pub static V_TABLE_MODULE_GRAPH_SPEC_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_GRAPH_SPEC_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_module_graph_spec_tuple),
    copy: None,
});

pub static V_TABLE_SOURCE_MODULE_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SOURCE_MODULE_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_source_module_spec),
    copy: None,
});

pub static V_TABLE_STRING_BASIC_STRING_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_BASIC_STRING.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_basic_string),
    copy: None,
});

pub static V_TABLE_RECURSION_GROUP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_RECURSION_GROUP.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_recursion_group),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_5.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_tuple_5),
    copy: None,
});

pub static V_TABLE_U8_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_ARRAY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_array),
    copy: None,
});

pub static V_TABLE_NUM_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NUM_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_num_type),
    copy: None,
});

pub static V_TABLE_SHARED_FLAG: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SHARED_FLAG.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_shared_flag),
    copy: None,
});

pub static V_TABLE_FLAG_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_flag),
    copy: None,
});

pub static V_TABLE_MODULE_GRAPH_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_GRAPH_SPEC.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_module_graph_spec),
    copy: None,
});

pub static V_TABLE_EDGE_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_SPEC_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_edge_spec_vector),
    copy: None,
});

pub static V_TABLE_FUZZ_EXT_MUL_PAIRWISE_TREE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_EXT_MUL_PAIRWISE_TREE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_fuzz_ext_mul_pairwise_tree),
    copy: None,
});

pub static V_TABLE_OP_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_OP_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_op_kind),
    copy: None,
});

pub static V_TABLE_I32_SET_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_SET_TUPLE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_set_tuple),
    copy: None,
});

pub static V_TABLE_NULLABILITY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NULLABILITY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_nullability),
    copy: None,
});

pub static V_TABLE_SUB_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SUB_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_sub_type),
    copy: None,
});

pub static V_TABLE_SOURCE_MODULE_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SOURCE_MODULE_SPEC_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_source_module_spec_vector),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_driver_action_kind),
    copy: None,
});

pub static V_TABLE_VALUE_DOMAIN: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_DOMAIN.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_value_domain),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple_2),
    copy: None,
});

pub static V_TABLE_EDGE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_KIND.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_edge_kind),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY_2.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_simd128_array_2),
    copy: None,
});

pub static V_TABLE_U16_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u16),
    copy: None,
});

pub static V_TABLE_VAL_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VAL_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_val_type),
    copy: None,
});

pub static V_TABLE_U16_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u16_vector),
    copy: None,
});

pub static V_TABLE_FUZZ_BINOP_OP_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_BINOP_OP_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_fuzz_binop_op_vector),
    copy: None,
});

pub static V_TABLE_I32_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_vector),
    copy: None,
});

pub static V_TABLE_STRUCT_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRUCT_TYPE.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_struct_type),
    copy: None,
});

pub static V_TABLE_STRING_PAIR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_PAIR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_string_pair),
    copy: None,
});

pub static V_TABLE_I32_SET: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_SET.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_set),
    copy: None,
});

pub static V_TABLE_I32_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_array),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_6.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_wasm_opcode_tuple_6),
    copy: None,
});

pub static V_TABLE_SUB_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SUB_TYPE_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_sub_type_vector),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_3.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_i32_tuple_3),
    copy: None,
});

pub static V_TABLE_U8_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_VECTOR.p().cast(),
    destroy: Some(AnyBase::destroy_impl_plain_u8_vector),
    copy: None,
});

impl AnyBase {
    #[inline]
    pub unsafe fn has_value(&self) -> bool {
        if !(self.vtable.is_null() == self.value.is_null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                48,
                c"(vtable_ == nullptr) == (value_ == nullptr)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<45>(Ptr::new(rt::literal(b"Inconsistent state between value and vtable.\0"))),
            );
        }
        !self.value.is_null()
    }

    #[inline]
    pub unsafe fn has_flag(&self) -> bool { self.has_value() && self.vtable.type_id == *TYPE_ID_FLAG.p() }

    #[inline]
    pub unsafe fn get_as_mut_regexp_dfa_edge(&self) -> Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                60,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                61,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn get_as_mut_flag(&self) -> Ptr<Flag> {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                60,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has_flag() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                61,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn get_as_regexp_dfa_edge(&self) -> Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                67,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                68,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn get_as_flag(&self) -> Ptr<Flag> {
        if !self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                67,
                c"has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<17>(Ptr::new(rt::literal(b"Object is empty!\0"))),
            );
        }
        if !self.has_flag() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                68,
                c"Has<T>()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<12>(Ptr::new(rt::literal(b"Wrong type!\0"))),
            );
        }
        self.value.cast()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vtable: Ptr::null(), value: Ptr::null() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            vtable: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.vtable.p(), Ptr::to(&mut Ptr::null())),
            value: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.value.p(), Ptr::to(&mut Ptr::null())),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        self.dispose();
        self.m().vtable = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.vtable.p(), Ptr::to(&mut Ptr::null()));
        self.m().value = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.value.p(), Ptr::to(&mut Ptr::null()));
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.dispose(); }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.has_value() {
            rt::known(self.vtable.destroy)(self.value.raw());
        }
    }

    #[inline]
    pub unsafe fn copy_from(&self, other: Ptr<Self>) {
        if !!self.has_value() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                108,
                c"!has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<33>(Ptr::new(rt::literal(b"CopyFrom called on a full object\0"))),
            );
        }
        if other.has_value() {
            self.m().vtable = other.vtable;
            self.m().value = Ptr::new(rt::known(self.vtable.copy)(other.value.raw()));
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value(p: Ptr<rt::c_void>) {
        if !p.cast::<Value>().is_null() {
            dispose_33(p.raw() as *mut Value);
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_value(p0: *mut rt::c_void) { Self::destroy_impl_value(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_bool(p0: *mut rt::c_void) { Self::destroy_impl::<bool>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i8(p0: *mut rt::c_void) { Self::destroy_impl::<i8>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_f64(p0: *mut rt::c_void) { Self::destroy_impl::<f64>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_value_domain(p: Ptr<rt::c_void>) {
        if !p.cast::<Domain<Value>>().is_null() {
            p.cast::<Domain<Value>>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_value_domain(p0: *mut rt::c_void) { Self::destroy_impl_value_domain(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any(p: Ptr<rt::c_void>) {
        if !p.cast::<CopyableAny>().is_null() {
            p.cast::<CopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_copyable_any(p0: *mut rt::c_void) { Self::destroy_impl_copyable_any(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type(p0: *mut rt::c_void) {
        Self::destroy_impl::<ElementOfImplCorpusType>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_ast_node(p: Ptr<rt::c_void>) {
        if !p.cast::<ASTNode>().is_null() {
            p.cast::<ASTNode>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_ast_node(p0: *mut rt::c_void) { Self::destroy_impl_ast_node(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i32(p0: *mut rt::c_void) { Self::destroy_impl::<i32>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i32_array(p0: *mut rt::c_void) {
        Self::destroy_impl::<array<i32, 4>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8_array(p0: *mut rt::c_void) { Self::destroy_impl::<array<u8, 16>>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_simd128_array(p0: *mut rt::c_void) {
        Self::destroy_impl::<array<Simd128, 2>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_simd128_array_2(p0: *mut rt::c_void) {
        Self::destroy_impl::<array<Simd128, 3>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_simd128_array_3(p0: *mut rt::c_void) {
        Self::destroy_impl::<array<Simd128, 4>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<CopyableAny, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<ElementOfImplCorpusType, allocator<__list_node<usize>>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_list(p0: *mut rt::c_void) { Self::destroy_impl_list::<i32, _>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i8_list_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleI8, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<
            tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            _,
        >(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_list_2(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleElementOfImplCorpusTypeU8, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8_list_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleU8ListU8, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_string_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleStringBasicStringCopyableAny, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i8_list_variant(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleI8Variant, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_3(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleElementOfImplCorpusTypeVariant, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_variant_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleElementOfImplCorpusTypeVariantList, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_8(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleElementOfImplCorpusTypeVariantVariant, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<TupleU8ElementOfImplCorpusType, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_tuple_variant_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list::<VariantVariant, _>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_string_map(p: Ptr<rt::c_void>) {
        if !p.cast::<MapValueString>().is_null() {
            p.cast::<MapValueString>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_map(p0: *mut rt::c_void) { Self::destroy_impl_string_map(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_string_pair(p: Ptr<rt::c_void>) {
        if !p.cast::<pair<string, Value>>().is_null() {
            p.cast::<pair<string, Value>>().destroy_2();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_pair(p0: *mut rt::c_void) { Self::destroy_impl_string_pair(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_i32(p: Ptr<rt::c_void>) {
        if !p.cast::<SetI32AllocatorI32>().is_null() {
            p.cast::<SetI32AllocatorI32>().destroy_2();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_i32_set(p0: *mut rt::c_void) { Self::destroy_impl_i32(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_string_basic_string(p: Ptr<rt::c_void>) {
        if !p.cast::<string>().is_null() {
            p.cast::<string>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_basic_string(p0: *mut rt::c_void) {
        Self::destroy_impl_string_basic_string(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_bool_tuple(p0: *mut rt::c_void) { Self::destroy_impl::<TupleBool>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i8_tuple_tuple(p0: *mut rt::c_void) { Self::destroy_impl::<TupleI8>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_f64_tuple(p0: *mut rt::c_void) { Self::destroy_impl::<TupleF64>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<CopyableAny, CopyableAny, CopyableAny>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleCopyableAnyCopyableAny>().is_null() {
            p.cast::<TupleCopyableAnyCopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple_3(p0: *mut rt::c_void) {
        Self::destroy_impl_copyable_any_tuple(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_2(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleCopyableAny>().is_null() {
            p.cast::<TupleCopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple_4(p0: *mut rt::c_void) {
        Self::destroy_impl_copyable_any_tuple_2(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleElementOfImplCorpusTypeCopyableAny>().is_null() {
            p.cast::<TupleElementOfImplCorpusTypeCopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl_element_of_impl_corpus_type(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_3(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_2(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>().is_null() {
            p.cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_4(p0: *mut rt::c_void) {
        Self::destroy_impl_element_of_impl_corpus_type_2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_3(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>().is_null() {
            p.cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_5(p0: *mut rt::c_void) {
        Self::destroy_impl_element_of_impl_corpus_type_3(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_6(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_7(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple_13<ElementOfImplCorpusType, u8, bool>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_8(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_9(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_10(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleElementOfImplCorpusTypeU8>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_11(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple_1_3>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_ast_node_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<ASTNode, CopyableAny, CopyableAny>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple<i32, i32, tuple_1_2>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<i32, i32, vector<u8, allocator<u8>>, bool>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_tuple_3(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<i32, i32, vector<u8, allocator<u8>>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_tuple_4(p0: *mut rt::c_void) { Self::destroy_impl::<tuple_1_2>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_i32_array_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleArray<array<i32, 4>>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_simd128_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleSimd128ArraySimd128>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_list_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple::<CopyableAny>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_list_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple_2::<i32>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8_tuple_list_2(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<
            list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            list<ElementOfImplCorpusType, allocator<usize>>,
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        >(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_string_tuple_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple::<TupleStringBasicStringCopyableAny>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_4(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple_2::<TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_3(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleVariant>().is_null() {
            p.cast::<TupleVariant>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_tuple_list(p0: *mut rt::c_void) { Self::destroy_impl_tuple_3(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_tuple_variant_variant(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple::<TupleElementOfImplCorpusTypeVariantVariant>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_u8(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleU8ListU8>().is_null() {
            p.cast::<TupleU8ListU8>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_u8_tuple_list(p0: *mut rt::c_void) { Self::destroy_impl_u8(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_variant_list(p0: *mut rt::c_void) {
        Self::destroy_impl_list_tuple::<VariantVariant>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_set(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleI32Set>().is_null() {
            p.cast::<TupleI32Set>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_i32_set_tuple(p0: *mut rt::c_void) { Self::destroy_impl_i32_set(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleStringBasicStringCopyableAny>().is_null() {
            p.cast::<TupleStringBasicStringCopyableAny>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_tuple(p0: *mut rt::c_void) { Self::destroy_impl_string_tuple(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_2(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleStringBasicStringString>().is_null() {
            p.cast::<TupleStringBasicStringString>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl_string_tuple_2(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_string_tuple_3(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<string, Flags<i32, i32, i32>, vector<u8, allocator<u8>>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_string_tuple_4(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<string, Flags<i32, i32, i32>, vector<u16, allocator<u16>>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_3(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleStringBasicStringI8>().is_null() {
            p.cast::<TupleStringBasicStringI8>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_string_tuple_5(p0: *mut rt::c_void) {
        Self::destroy_impl_string_tuple_3(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_tuple(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleTuple<TupleCopyableAny>>().is_null() {
            p.cast::<TupleTuple<TupleCopyableAny>>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_copyable_any_tuple_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl_copyable_any_tuple_tuple(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleTuple<tuple_1_3>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_list(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleU8Tuple>().is_null() {
            p.cast::<TupleU8Tuple>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_u8_tuple_tuple(p0: *mut rt::c_void) { Self::destroy_impl_u8_list(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_9(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleElementOfImplCorpusTypeTuple>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i8_tuple_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleI8Variant>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_2(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_tuple_variant_list_2(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple::<
            VariantElementOfImplCorpusType,
            bool,
            variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
        >(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_7(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleElementOfImplCorpusTypeVariantVariant>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_flag_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleFlagVariant>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_vector(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleI32VectorI32>().is_null() {
            p.cast::<TupleI32VectorI32>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_i32_vector_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_i32_vector(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_module_vector(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleModule>().is_null() {
            p.cast::<TupleModule>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_module_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_module_vector(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleU8ElementOfImplCorpusType>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u32_tuple(p0: *mut rt::c_void) { Self::destroy_impl::<tuple_1_4>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_module_graph_spec_tuple(p: Ptr<rt::c_void>) {
        if !p.cast::<TupleModuleGraphSpec>().is_null() {
            p.cast::<TupleModuleGraphSpec>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_module_graph_spec_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl_module_graph_spec_tuple(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleWasmOpcodeBoolSimd128>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple_2(p0: *mut rt::c_void) {
        Self::destroy_impl::<tuple<WasmOpcode, Float32, Float32>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple_3(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleWasmOpcode>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple_4(p0: *mut rt::c_void) {
        Self::destroy_impl_tuple_2::<WasmOpcode, WasmOpcode, Simd128, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple_5(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleWasmOpcodeSimd128Simd128>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wasm_opcode_tuple_6(p0: *mut rt::c_void) {
        Self::destroy_impl::<TupleWasmOpcodeWasmOpcodeSimd128>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i8_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_variant(p0: *mut rt::c_void) {
        Self::destroy_impl_variant::<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_copyable_any_variant_2(p0: *mut rt::c_void) {
        Self::destroy_impl_variant::<TraitsString, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant_2(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant_3(p0: *mut rt::c_void) {
        Self::destroy_impl_variant::<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant_4(p0: *mut rt::c_void) {
        Self::destroy_impl_variant::<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_variant_5(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>(
            Ptr::new(p0),
        )
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_2<8, CopyAssignmentElementOfImplCorpusType>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_5(p0: *mut rt::c_void) {
        Self::destroy_impl_variant_2::<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            TupleElementOfImplCorpusTypeTuple,
            _,
        >(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_list(p0: *mut rt::c_void) {
        Self::destroy_impl_variant::<__traits_2<TupleVariant, TupleVariant>, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_element_of_impl_corpus_type_tuple_variant_6(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_flag_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_3<__traits_2<Flag, Flag>, UnionFlag>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_generic_kind_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_function_type_variant(p0: *mut rt::c_void) {
        Self::destroy_impl_variant_2::<FunctionType, StructType, ArrayType, _>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_num_type_variant(p0: *mut rt::c_void) {
        Self::destroy_impl::<VariantNumType>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_value_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector_2::<Value>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_regexp_dfa_edge(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<RegexpDFAEdge>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_i32_vector(p0: *mut rt::c_void) { Self::destroy_impl_vector::<i32>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_u8_vector(p0: *mut rt::c_void) { Self::destroy_impl_vector::<u8>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_u16_vector(p0: *mut rt::c_void) { Self::destroy_impl_vector::<u16>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_driver_action_spec_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<DriverActionSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_edge_spec_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<EdgeSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_source_module_spec_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector_2::<SourceModuleSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_stmt_spec_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<StmtSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_synthetic_module_kind_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<SyntheticModuleKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_fuzz_binop_op_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<FuzzBinopOp>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_field_type_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<FieldType>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_module_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector_2::<Module>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_recursion_group_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector_2::<RecursionGroup>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_sub_type_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector_2::<SubType>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_val_type_vector(p0: *mut rt::c_void) {
        Self::destroy_impl_vector::<ValType>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_u8(p0: *mut rt::c_void) { Self::destroy_impl::<u8>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_u32(p0: *mut rt::c_void) { Self::destroy_impl::<u32>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_u16(p0: *mut rt::c_void) { Self::destroy_impl::<u16>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_default_export_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<DefaultExportKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_driver_action_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<DriverActionKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_driver_action_spec(p0: *mut rt::c_void) {
        Self::destroy_impl::<DriverActionSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_edge_kind(p0: *mut rt::c_void) { Self::destroy_impl::<EdgeKind>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_edge_spec(p0: *mut rt::c_void) { Self::destroy_impl::<EdgeSpec>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_module_graph_spec(p: Ptr<rt::c_void>) {
        if !p.cast::<ModuleGraphSpec>().is_null() {
            p.cast::<ModuleGraphSpec>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_module_graph_spec(p0: *mut rt::c_void) {
        Self::destroy_impl_module_graph_spec(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_op_kind(p0: *mut rt::c_void) { Self::destroy_impl::<OpKind>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_source_module_spec(p: Ptr<rt::c_void>) {
        if !p.cast::<SourceModuleSpec>().is_null() {
            p.cast::<SourceModuleSpec>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_source_module_spec(p0: *mut rt::c_void) {
        Self::destroy_impl_source_module_spec(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_stmt_spec(p0: *mut rt::c_void) { Self::destroy_impl::<StmtSpec>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_synthetic_module_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<SyntheticModuleKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_then_export_spec(p0: *mut rt::c_void) {
        Self::destroy_impl::<ThenExportSpec>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_then_settle_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<ThenSettleKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_wrapper_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<WrapperKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_flags(p0: *mut rt::c_void) {
        Self::destroy_impl::<Flags<i32, i32, i32>>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_shared_flag(p0: *mut rt::c_void) { Self::destroy_impl::<SharedFlag>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_float32(p0: *mut rt::c_void) { Self::destroy_impl::<Float32>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_simd128(p0: *mut rt::c_void) { Self::destroy_impl::<Simd128>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_flag(p0: *mut rt::c_void) { Self::destroy_impl::<Flag>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_fuzz_binop_op(p0: *mut rt::c_void) {
        Self::destroy_impl::<FuzzBinopOp>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_fuzz_ext_mul_pairwise_tree(p0: *mut rt::c_void) {
        Self::destroy_impl::<FuzzExtMulPairwiseTree>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_generic_kind(p0: *mut rt::c_void) {
        Self::destroy_impl::<GenericKind>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_nullability(p0: *mut rt::c_void) {
        Self::destroy_impl::<Nullability>(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_value_type(p0: *mut rt::c_void) { Self::destroy_impl::<ValueType>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_wasm_opcode(p0: *mut rt::c_void) { Self::destroy_impl::<WasmOpcode>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_array_type(p0: *mut rt::c_void) { Self::destroy_impl::<ArrayType>(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_field_type(p0: *mut rt::c_void) { Self::destroy_impl::<FieldType>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_function_type(p: Ptr<rt::c_void>) {
        if !p.cast::<FunctionType>().is_null() {
            p.cast::<FunctionType>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_function_type(p0: *mut rt::c_void) {
        Self::destroy_impl_function_type(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn destroy_impl_module(p: Ptr<rt::c_void>) {
        if !p.cast::<Module>().is_null() {
            p.cast::<Module>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_module(p0: *mut rt::c_void) { Self::destroy_impl_module(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_num_type(p0: *mut rt::c_void) { Self::destroy_impl::<NumType>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_recursion_group(p: Ptr<rt::c_void>) {
        if !p.cast::<RecursionGroup>().is_null() {
            p.cast::<RecursionGroup>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_recursion_group(p0: *mut rt::c_void) {
        Self::destroy_impl_recursion_group(Ptr::new(p0))
    }

    pub unsafe fn destroy_impl_plain_ref_type(p0: *mut rt::c_void) { Self::destroy_impl::<RefType>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_struct_type(p: Ptr<rt::c_void>) {
        if !p.cast::<StructType>().is_null() {
            p.cast::<StructType>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_struct_type(p0: *mut rt::c_void) { Self::destroy_impl_struct_type(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn destroy_impl_sub_type(p: Ptr<rt::c_void>) {
        if !p.cast::<SubType>().is_null() {
            p.cast::<SubType>().destroy();
            rt::operator_delete(p);
        }
    }

    pub unsafe fn destroy_impl_plain_sub_type(p0: *mut rt::c_void) { Self::destroy_impl_sub_type(Ptr::new(p0)) }

    pub unsafe fn destroy_impl_plain_val_type(p0: *mut rt::c_void) { Self::destroy_impl::<ValType>(Ptr::new(p0)) }

    pub unsafe fn copy_impl_plain_bool(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<bool>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<i8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_f64(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<f64>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        rt::new_at(rt::operator_new(size_of::<CopyableAny>()).cast::<CopyableAny>(), CopyableAny::new_copy(p.cast()))
            .cast()
    }

    pub unsafe fn copy_impl_plain_copyable_any(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_copyable_any(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<ElementOfImplCorpusType>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_ast_node(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 = rt::operator_new(size_of::<ASTNode>()).cast::<ASTNode>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_ast_node(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_ast_node(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<i32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_array(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<array<i32, 4>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_array(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<array<u8, 16>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<CopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<ElementOfImplCorpusType>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<i32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8_list_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleI8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_list_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleElementOfImplCorpusTypeU8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_list_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleU8ListU8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_string_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleStringBasicStringCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8_list_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleI8Variant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_variant_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleElementOfImplCorpusTypeVariantList>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_8(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleElementOfImplCorpusTypeVariantVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<TupleU8ElementOfImplCorpusType>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_tuple_variant_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list::<VariantVariant>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_string(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        rt::new_at(rt::operator_new(size_of::<string>()).cast::<string>(), string::new_copy(p.cast())).cast()
    }

    pub unsafe fn copy_impl_plain_string_basic_string(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_string(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_bool_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleBool>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8_tuple_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleI8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_f64_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleF64>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_2::<CopyableAny, CopyableAny, CopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleCopyableAnyCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple_4(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleElementOfImplCorpusTypeCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_4(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>())
            .cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_5(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_element_of_impl_corpus_type(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_6(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_7(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple_13<ElementOfImplCorpusType, u8, bool>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_8(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_9(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_10(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleElementOfImplCorpusTypeU8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_11(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple_1_3>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_ast_node_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_3::<ASTNode, CopyableAny, CopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple<i32, i32, tuple_1_2>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_tuple_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleI32I32U8Allocator>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_tuple_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_2::<i32, i32, vector<u8, allocator<u8>>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_tuple_4(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple_1_2>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_array_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleArray<array<i32, 4>>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_list_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple::<CopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_list_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple_2::<i32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_tuple_list_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_3::<
            list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            list<ElementOfImplCorpusType, allocator<usize>>,
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn copy_impl_plain_string_tuple_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple::<TupleStringBasicStringCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_4(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple_2::<TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_4(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 = rt::operator_new(size_of::<TupleVariant>()).cast::<TupleVariant>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_tuple_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_4(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_tuple_variant_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple::<TupleElementOfImplCorpusTypeVariantVariant>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_u8(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 = rt::operator_new(size_of::<TupleU8ListU8>()).cast::<TupleU8ListU8>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_u8_tuple_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_u8(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_variant_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_list_tuple::<VariantVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_string_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleStringBasicStringCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_string_tuple_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleStringBasicStringString>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_string_tuple_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleStringBasicStringI8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleCopyableAnyTupleCopyableAny>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_tuple_tuple_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleTuple<TupleCopyableAny>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleTuple<tuple_1_3>>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_u8_list(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 = rt::operator_new(size_of::<TupleU8Tuple>()).cast::<TupleU8Tuple>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_u8_tuple_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_u8_list(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_9(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleElementOfImplCorpusTypeTuple>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8_tuple_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleI8Variant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleElementOfImplCorpusTypeVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_tuple_variant_list_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple_3::<
            VariantElementOfImplCorpusType,
            bool,
            variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_7(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleElementOfImplCorpusTypeVariantVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_flag_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleFlagVariant>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_vector_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_tuple::<TupleI32VectorI32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<TupleU8ElementOfImplCorpusType>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u32_tuple(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<tuple_1_4>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i8_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_variant::<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, _>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_copyable_any_variant_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_variant::<TraitsString, _>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>(Ptr::new(p0))
            .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant_2(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant_3(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_variant::<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant_4(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_variant::<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_variant_5(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>(
            Ptr::new(p0),
        )
        .raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_2<8, CopyAssignmentElementOfImplCorpusType>>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant(p: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let p_2 =
            rt::operator_new(size_of::<VariantElementOfImplCorpusType>()).cast::<VariantElementOfImplCorpusType>();
        p_2.construct_copy(p.cast());
        p_2.cast()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_5(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_element_of_impl_corpus_type_variant(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_list(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_variant::<__traits_2<TupleVariant, TupleVariant>, _>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_element_of_impl_corpus_type_tuple_variant_6(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_flag_variant(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<variant_3<__traits_2<Flag, Flag>, UnionFlag>>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_regexp_dfa_edge(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_vector::<RegexpDFAEdge>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_i32_vector(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_vector::<i32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8_vector(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_vector::<u8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u16_vector(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl_vector::<u16>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u8(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<u8>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u32(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<u32>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_u16(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<u16>(Ptr::new(p0)).raw()
    }

    pub unsafe fn copy_impl_plain_flag(p0: *mut rt::c_void) -> *mut rt::c_void {
        Self::copy_impl::<Flag>(Ptr::new(p0)).raw()
    }
}

pub trait VTable: Sized {
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable>;
}

rt::forward!(tuple<CopyableAny, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_3);
rt::forward!(f64 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_F64);
rt::forward!(list<TupleI8, allocator<TupleI8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_LIST_TUPLE);
rt::forward!(variant_2<8, CopyAssignmentElementOfImplCorpusType> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT);
rt::forward!(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11);
rt::forward!(TupleElementOfImplCorpusTypeVariantVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7);
rt::forward!(tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8);
rt::forward!(TupleI32VectorI32 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_VECTOR_TUPLE);
rt::forward!(TupleStringBasicStringString as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_2);
rt::forward!(u8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8);
rt::forward!(TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_TUPLE_VARIANT_VARIANT);
rt::forward!(tuple<i32, i32, tuple_1_2> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_2);
rt::forward!(variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_VARIANT);
rt::forward!(TupleArray<array<i32, 4>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_ARRAY_TUPLE);
rt::forward!(TupleU8ListTupleU8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_TUPLE_LIST_2);
rt::forward!(TupleTuple<TupleCopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_TUPLE);
rt::forward!(TupleCopyableAnyCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_2);
rt::forward!(TupleI8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_TUPLE_TUPLE);
rt::forward!(ElementOfImplCorpusType as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE);
rt::forward!(list<TupleU8ListU8, allocator<TupleU8ListU8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_LIST_TUPLE);
rt::forward!(list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_LIST);
rt::forward!(TupleElementOfImplCorpusTypeU8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2);
rt::forward!(i8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8);
rt::forward!(ASTNode as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_AST_NODE);
rt::forward!(list<VariantVariant, allocator<VariantVariant>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_TUPLE_VARIANT_LIST);
rt::forward!(tuple_1_3 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE);
rt::forward!(ListElementOfImplCorpusType as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2);
rt::forward!(list<CopyableAny, allocator<CopyableAny>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_LIST);
rt::forward!(TupleCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE);
rt::forward!(TupleI32I32U8Allocator as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_4);
rt::forward!(VariantCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_VARIANT);
rt::forward!(VariantElementOfImplCorpusType as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5);
rt::forward!(tuple_13<ElementOfImplCorpusType, u8, bool> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7);
rt::forward!(tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4);
rt::forward!(VariantI8TupleU16 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5);
rt::forward!(VariantVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_LIST);
rt::forward!(u32 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U32);
rt::forward!(variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2);
rt::forward!(TupleStringBasicStringCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_3);
rt::forward!(tuple_1_2 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE);
rt::forward!(TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_LIST);
rt::forward!(list<i32, allocator<i32>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_LIST);
rt::forward!(i32 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32);
rt::forward!(TupleTuple<tuple_1_3> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE);
rt::forward!(TupleU8ListU8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_TUPLE_LIST);
rt::forward!(TupleElementOfImplCorpusTypeCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5);
rt::forward!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST);
rt::forward!(tuple_1_4 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U32_TUPLE);
rt::forward!(variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6);
rt::forward!(list<ElementOfImplCorpusType, allocator<usize>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST);
rt::forward!(list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VARIANT_TUPLE);
rt::forward!(bool as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_BOOL);
rt::forward!(TupleVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_TUPLE_LIST);
rt::forward!(TupleU8Tuple as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_TUPLE_TUPLE);
rt::forward!(TupleElementOfImplCorpusTypeTuple as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9);
rt::forward!(list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8);
rt::forward!(string as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_BASIC_STRING);
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_VARIANT_2);
rt::forward!(TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9);
rt::forward!(TupleFlagVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FLAG_TUPLE);
rt::forward!(TupleStringBasicStringI8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE);
rt::forward!(array<u8, 16> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_ARRAY);
rt::forward!(TupleElementOfImplCorpusTypeVariantList as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_TUPLE_VARIANT_LIST_2);
rt::forward!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_REGEXP_DFA_EDGE);
rt::forward!(TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4);
rt::forward!(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10);
rt::forward!(TupleI8Variant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_TUPLE_VARIANT);
rt::forward!(variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT);
rt::forward!(TupleBool as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_BOOL_TUPLE);
rt::forward!(TupleElementOfImplCorpusTypeVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2);
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3);
rt::forward!(TupleU8ElementOfImplCorpusType as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_TUPLE);
rt::forward!(u16 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U16);
rt::forward!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3);
rt::forward!(TupleListList<list<i32, allocator<i32>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_LIST_TUPLE);
rt::forward!(tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_4);
rt::forward!(list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_LIST);
rt::forward!(TupleList<list<CopyableAny, allocator<CopyableAny>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_LIST_TUPLE);
rt::forward!(list<TupleI8Variant, allocator<TupleI8Variant>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_LIST_VARIANT);
rt::forward!(vector<u16, allocator<u16>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U16_VECTOR);
rt::forward!(vector<i32, allocator<i32>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_VECTOR);
rt::forward!(crate::lib::tuple::TupleElementOfImplCorpusTypeVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE);
rt::forward!(variant_3<__traits_2<Flag, Flag>, UnionFlag> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FLAG_VARIANT);
rt::forward!(tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3);
rt::forward!(tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6);
rt::forward!(TupleCopyableAnyTupleCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_TUPLE_2);
rt::forward!(CopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY);
rt::forward!(array<i32, 4> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_ARRAY);
rt::forward!(TupleF64 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_F64_TUPLE);
rt::forward!(TupleList<list<VariantVariant, allocator<VariantVariant>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VARIANT_LIST);
rt::forward!(VariantI8TupleU8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4);
rt::forward!(tuple<ASTNode, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_AST_NODE_TUPLE);
rt::forward!(TupleI32I32U8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_3);
rt::forward!(vector<u8, allocator<u8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_VECTOR);

pub trait VTable_2: Sized {
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable>;
}

rt::forward!(TupleStringBasicStringFlagsU16 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_7);
rt::forward!(f64 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_F64_2);
rt::forward!(StmtSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STMT_SPEC);
rt::forward!(Value as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VALUE);
rt::forward!(TupleI32VectorI32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_VECTOR_TUPLE_2);
rt::forward!(TupleStringBasicStringString as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_5);
rt::forward!(u8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_2);
rt::forward!(WrapperKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WRAPPER_KIND);
rt::forward!(vector<ValType, allocator<ValType>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VAL_TYPE_VECTOR);
rt::forward!(vector<SyntheticModuleKind, allocator<SyntheticModuleKind>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SYNTHETIC_MODULE_KIND_VECTOR);
rt::forward!(vector<StmtSpec, allocator<StmtSpec>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STMT_SPEC_VECTOR);
rt::forward!(EdgeSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_EDGE_SPEC);
rt::forward!(vector<DriverActionSpec, allocator<DriverActionSpec>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_DRIVER_ACTION_SPEC_VECTOR);
rt::forward!(i8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_2);
rt::forward!(DefaultExportKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_DEFAULT_EXPORT_KIND);
rt::forward!(MapValueString as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_MAP);
rt::forward!(vector<Module, allocator<Module>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE_VECTOR);
rt::forward!(TupleWasmOpcodeSimd128Simd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_5);
rt::forward!(ValueType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VALUE_TYPE);
rt::forward!(TupleI32I32U8Allocator as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_7);
rt::forward!(TupleModule as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE_TUPLE);
rt::forward!(ThenSettleKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_THEN_SETTLE_KIND);
rt::forward!(TupleWasmOpcodeBoolSimd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_3);
rt::forward!(TupleWasmOpcodeFuzzBinopOpFuzzBinopOp as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_6);
rt::forward!(RefType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_REF_TYPE);
rt::forward!(SyntheticModuleKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SYNTHETIC_MODULE_KIND);
rt::forward!(variant_2<8, CopyAssignmentArrayType> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUNCTION_TYPE_VARIANT);
rt::forward!(u32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U32_2);
rt::forward!(array<Simd128, 4> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_ARRAY_3);
rt::forward!(TupleSimd128ArraySimd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_TUPLE);
rt::forward!(FuzzBinopOp as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUZZ_BINOP_OP);
rt::forward!(Module as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE);
rt::forward!(tuple_1_2 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_5);
rt::forward!(vector<RecursionGroup, allocator<RecursionGroup>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_RECURSION_GROUP_VECTOR);
rt::forward!(vector<Value, allocator<Value>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VALUE_VECTOR);
rt::forward!(FunctionType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUNCTION_TYPE);
rt::forward!(ThenExportSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_THEN_EXPORT_SPEC);
rt::forward!(FieldType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FIELD_TYPE);
rt::forward!(Simd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128);
rt::forward!(i32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_2);
rt::forward!(DriverActionSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_DRIVER_ACTION_SPEC);
rt::forward!(VariantNumType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_NUM_TYPE_VARIANT);
rt::forward!(Flags<i32, i32, i32> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FLAGS);
rt::forward!(variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_GENERIC_KIND_VARIANT);
rt::forward!(TupleStringBasicStringFlagsU8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_6);
rt::forward!(vector<FieldType, allocator<FieldType>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FIELD_TYPE_VECTOR);
rt::forward!(Float32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FLOAT32);
rt::forward!(TupleWasmOpcode as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE);
rt::forward!(ArrayType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ARRAY_TYPE);
rt::forward!(bool as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_BOOL_2);
rt::forward!(array<Simd128, 2> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_ARRAY);
rt::forward!(TupleModuleGraphSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE_GRAPH_SPEC_TUPLE);
rt::forward!(SourceModuleSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SOURCE_MODULE_SPEC);
rt::forward!(string as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_BASIC_STRING_2);
rt::forward!(RecursionGroup as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_RECURSION_GROUP);
rt::forward!(TupleStringBasicStringI8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_4);
rt::forward!(array<u8, 16> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_ARRAY_2);
rt::forward!(NumType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_NUM_TYPE);
rt::forward!(SharedFlag as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SHARED_FLAG);
rt::forward!(ModuleGraphSpec as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE_GRAPH_SPEC);
rt::forward!(vector<EdgeSpec, allocator<EdgeSpec>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_EDGE_SPEC_VECTOR);
rt::forward!(FuzzExtMulPairwiseTree as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUZZ_EXT_MUL_PAIRWISE_TREE);
rt::forward!(OpKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_OP_KIND);
rt::forward!(TupleI32Set as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_SET_TUPLE);
rt::forward!(Nullability as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_NULLABILITY);
rt::forward!(SubType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SUB_TYPE);
rt::forward!(vector<SourceModuleSpec, allocator<SourceModuleSpec>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SOURCE_MODULE_SPEC_VECTOR);
rt::forward!(DriverActionKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_DRIVER_ACTION_KIND);
rt::forward!(Domain<Value> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VALUE_DOMAIN);
rt::forward!(tuple<WasmOpcode, Float32, Float32> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_2);
rt::forward!(EdgeKind as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_EDGE_KIND);
rt::forward!(array<Simd128, 3> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_ARRAY_2);
rt::forward!(u16 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U16_2);
rt::forward!(ValType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_VAL_TYPE);
rt::forward!(vector<u16, allocator<u16>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U16_VECTOR_2);
rt::forward!(vector<FuzzBinopOp, allocator<FuzzBinopOp>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUZZ_BINOP_OP_VECTOR);
rt::forward!(vector<i32, allocator<i32>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_VECTOR_2);
rt::forward!(StructType as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRUCT_TYPE);
rt::forward!(pair<string, Value> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_PAIR);
rt::forward!(SetI32AllocatorI32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_SET);
rt::forward!(array<i32, 4> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_ARRAY_2);
rt::forward!(TupleWasmOpcodeWasmOpcodeSimd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_4);
rt::forward!(vector<SubType, allocator<SubType>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SUB_TYPE_VECTOR);
rt::forward!(TupleI32I32U8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_6);
rt::forward!(vector<u8, allocator<u8>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_VECTOR_2);

pub trait TypeId: Sized {
    unsafe fn value() -> &'static rt::Const<Ptr<rt::c_void>>;
}

/// These classes are similar to `std::any` but we implement our own because:
///  - We need a move only implementation of it for certain cases (MoveOnlyAny),
///    and `std::any` requires copyability.
///  - The implicit conversions of `std::any` are dangerous and easy to use
///    wrong. The conversions here are explicit and require an
///    `std::in_place_type<T>` tag.
///  - `std::any` causes compile time issues when mixed with other generic
///    types like std::pair/std::tuple/etc, because of their aggressive SFINAE
///    checks.
///
///  To access the object you use Has<T>()/GetAs<T>() instead of any_cast.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOnlyAny {
    pub base: AnyBase,
}

rt::derives!(MoveOnlyAny, base: AnyBase);

impl MoveOnlyAny {
    #[inline]
    pub unsafe fn with_in_place_type_t_value(p1: in_place_type_t<Value>, args: Ptr<Value>) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<Value>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<Value>()).cast::<Value>();
                construct_move_value(p.raw(), args.raw());
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t<T: Copy>(p1: in_place_type_t<T>, args: T) -> Self
    where
        T: VTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_3<T: Copy>(p1: in_place_type_t<T>, args: Ptr<T>) -> Self
    where
        T: VTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_2<T: Copy>(p1: in_place_type_t<T>, args: Ptr<T>) -> Self
    where
        T: VTable_2 + NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()).cast::<T>(),
                    <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_tuple<T: Copy, U: Copy, V: Copy>(
        p1: in_place_type_t<tuple_4<T, T, U, V>>,
        args: Ptr<tuple_4<T, T, U, V>>,
    ) -> Self
    where
        tuple_4<T, T, U, V>: VTable_2,
        TupleImplUsize_2<T, T, U, V>: NewMoveUsize,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_4<T, T, U, V>>()).cast::<tuple_4<T, T, U, V>>(),
                    tuple_4::<T, T, U, V>::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_value_domain(
        p1: in_place_type_t<Domain<Value>>,
        args: Ptr<Domain<Value>>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<Domain<Value>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<Domain<Value>>()).cast::<Domain<Value>>();
                    p.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_string_map(
        p1: in_place_type_t<MapValueString>,
        args: Ptr<MapValueString>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<MapValueString>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<MapValueString>()).cast::<MapValueString>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_string_pair(
        p1: in_place_type_t<pair<string, Value>>,
        args: Ptr<pair<string, Value>>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<pair<string, Value>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<pair<string, Value>>()).cast::<pair<string, Value>>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_i32(
        p1: in_place_type_t<SetI32AllocatorI32>,
        args: Ptr<SetI32AllocatorI32>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<SetI32AllocatorI32>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<SetI32AllocatorI32>()).cast::<SetI32AllocatorI32>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_i32_set(p1: in_place_type_t<TupleI32Set>, args: Ptr<TupleI32Set>) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<TupleI32Set>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<TupleI32Set>()).cast::<TupleI32Set>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_string_tuple(
        p1: in_place_type_t<TupleStringBasicStringString>,
        args: Ptr<TupleStringBasicStringString>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleStringBasicStringString>()).cast::<TupleStringBasicStringString>(),
                    TupleStringBasicStringString::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_string_tuple_2(
        p1: in_place_type_t<TupleStringBasicStringI8>,
        args: Ptr<TupleStringBasicStringI8>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleStringBasicStringI8>()).cast::<TupleStringBasicStringI8>(),
                    TupleStringBasicStringI8::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_i32_vector(
        p1: in_place_type_t<TupleI32VectorI32>,
        args: Ptr<TupleI32VectorI32>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleI32VectorI32>()).cast::<TupleI32VectorI32>(),
                    TupleI32VectorI32::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_function_type_variant(
        p1: in_place_type_t<variant_2<8, CopyAssignmentArrayType>>,
        args: Ptr<variant_2<8, CopyAssignmentArrayType>>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<variant_2<8, CopyAssignmentArrayType>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<variant_2<8, CopyAssignmentArrayType>>()).cast::<variant_2<
                        8,
                        CopyAssignmentArrayType,
                    >>(
                    );
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_flag(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()).cast::<Flag>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_generic_kind(p1: in_place_type_t<u32>, args: GenericKind) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_generic_kind(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<GenericKind>()).cast::<GenericKind>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_wasm_opcode(p1: in_place_type_t<u32>, args: WasmOpcode) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_wasm_opcode(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<WasmOpcode>()).cast::<WasmOpcode>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_function_type(
        p1: in_place_type_t<FunctionType>,
        args: Ptr<FunctionType>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<FunctionType>()).cast::<FunctionType>(),
                    FunctionType::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_struct_type(p1: in_place_type_t<StructType>, args: Ptr<StructType>) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<StructType>()).cast::<StructType>(), StructType::new_move(args)),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_sub_type(p1: in_place_type_t<SubType>, args: Ptr<SubType>) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<SubType>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<SubType>()).cast::<SubType>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: AnyBase::new() } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        AnyBase::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { AnyBase::destroy(self); }
}

impl rt::Destroy for MoveOnlyAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveOnlyAny) { MoveOnlyAny::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyableAny {
    pub base: AnyBase,
}

rt::derives!(CopyableAny, base: AnyBase);

impl CopyableAny {
    #[inline]
    pub unsafe fn new<T: Copy>(p1: in_place_type_t<T>, args: T) -> Self
    where
        T: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_type_t<T>, args: Ptr<T>) -> Self
    where
        T: VTable + NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()).cast::<T>(),
                    <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_list<T: Copy>(
        p1: in_place_type_t<list<T, allocator<T>>>,
        args: Ptr<list<T, allocator<T>>>,
    ) -> Self
    where
        list<T, allocator<T>>: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<list<T, allocator<T>>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<list<T, allocator<T>>>()).cast::<list<T, allocator<T>>>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: in_place_type_t<tuple_4<T, U, V, W>>,
        args: Ptr<tuple_4<T, U, V, W>>,
    ) -> Self
    where
        tuple_4<T, U, V, W>: VTable,
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<tuple_4<T, U, V, W>>()).cast::<tuple_4<T, U, V, W>>(),
                    tuple_4::<T, U, V, W>::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3<T: Copy>(p1: in_place_type_t<T>, args: Ptr<T>) -> Self
    where
        T: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_2<T: Copy, U: Copy, V: Copy>(
        p1: in_place_type_t<tuple<T, U, V>>,
        args: Ptr<tuple<T, U, V>>,
    ) -> Self
    where
        tuple<T, U, V>: VTable,
        __tuple_impl_3<T, U, V>: ConstructMoveUsize,
    {
        Self {
            base: AnyBase::with_in_place_t::<tuple<T, U, V>>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<tuple<T, U, V>>()).cast::<tuple<T, U, V>>();
                p.construct_move(args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_list_tuple<T: Copy>(
        p1: in_place_type_t<TupleList<list<T, allocator<T>>>>,
        args: Ptr<TupleList<list<T, allocator<T>>>>,
    ) -> Self
    where
        TupleList<list<T, allocator<T>>>: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<TupleList<list<T, allocator<T>>>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<TupleList<list<T, allocator<T>>>>())
                        .cast::<TupleList<list<T, allocator<T>>>>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_list_tuple_2<T: Copy>(
        p1: in_place_type_t<TupleListList<list<T, allocator<T>>>>,
        args: Ptr<TupleListList<list<T, allocator<T>>>>,
    ) -> Self
    where
        TupleListList<list<T, allocator<T>>>: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<TupleListList<list<T, allocator<T>>>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<TupleListList<list<T, allocator<T>>>>())
                        .cast::<TupleListList<list<T, allocator<T>>>>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_variant<T: Copy, U: Copy>(
        p1: in_place_type_t<variant<T, __copy_constructor<T, U>>>,
        args: Ptr<variant<T, __copy_constructor<T, U>>>,
    ) -> Self
    where
        variant<T, __copy_constructor<T, U>>: VTable,
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAt<
                T,
                __move_constructor<T, U>,
                U,
                __move_constructor<T, U>,
                GenericConstructClosure<T, __move_constructor<T, U>, U>,
            >,
    {
        Self {
            base: AnyBase::with_in_place_t::<variant<T, __copy_constructor<T, U>>>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<variant<T, __copy_constructor<T, U>>>())
                        .cast::<variant<T, __copy_constructor<T, U>>>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_ast_node(p1: in_place_type_t<ASTNode>, args: Ptr<ASTNode>) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<ASTNode>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<ASTNode>()).cast::<ASTNode>();
                p.construct_move(args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_copyable_any(
        p1: in_place_type_t<TupleCopyableAnyCopyableAny>,
        args: Ptr<TupleCopyableAnyCopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleCopyableAnyCopyableAny>()).cast::<TupleCopyableAnyCopyableAny>(),
                    TupleCopyableAnyCopyableAny::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copyable_any_2(p1: in_place_type_t<TupleCopyableAny>, args: Ptr<TupleCopyableAny>) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleCopyableAny>()).cast::<TupleCopyableAny>(),
                    TupleCopyableAny::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type(
        p1: in_place_type_t<TupleElementOfImplCorpusTypeCopyableAny>,
        args: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleElementOfImplCorpusTypeCopyableAny>())
                        .cast::<TupleElementOfImplCorpusTypeCopyableAny>(),
                    TupleElementOfImplCorpusTypeCopyableAny::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type_2(
        p1: in_place_type_t<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>())
                        .cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>(),
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type_3(
        p1: in_place_type_t<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>())
                        .cast::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_3(p1: in_place_type_t<TupleVariant>, args: Ptr<TupleVariant>) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<TupleVariant>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<TupleVariant>()).cast::<TupleVariant>();
                p.construct_move(args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_u8(p1: in_place_type_t<TupleU8ListU8>, args: Ptr<TupleU8ListU8>) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<TupleU8ListU8>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<TupleU8ListU8>()).cast::<TupleU8ListU8>();
                p.construct_move(args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_string(
        p1: in_place_type_t<TupleStringBasicStringCopyableAny>,
        args: Ptr<TupleStringBasicStringCopyableAny>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleStringBasicStringCopyableAny>())
                        .cast::<TupleStringBasicStringCopyableAny>(),
                    TupleStringBasicStringCopyableAny::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_string_2(
        p1: in_place_type_t<TupleStringBasicStringString>,
        args: Ptr<TupleStringBasicStringString>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleStringBasicStringString>()).cast::<TupleStringBasicStringString>(),
                    TupleStringBasicStringString::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_string_3(
        p1: in_place_type_t<TupleStringBasicStringI8>,
        args: Ptr<TupleStringBasicStringI8>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleStringBasicStringI8>()).cast::<TupleStringBasicStringI8>(),
                    TupleStringBasicStringI8::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copyable_any_tuple(
        p1: in_place_type_t<TupleTuple<TupleCopyableAny>>,
        args: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleTuple<TupleCopyableAny>>()).cast::<TupleTuple<TupleCopyableAny>>(),
                    TupleTuple::<TupleCopyableAny>::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_u8_list(p1: in_place_type_t<TupleU8Tuple>, args: Ptr<TupleU8Tuple>) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<TupleU8Tuple>(IN_PLACE, false_type { _empty: 0, _of: PhantomData }, {
                let p = rt::operator_new(size_of::<TupleU8Tuple>()).cast::<TupleU8Tuple>();
                p.construct_move(args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_i32(p1: in_place_type_t<TupleI32VectorI32>, args: Ptr<TupleI32VectorI32>) -> Self {
        Self {
            base: AnyBase::with_in_place_t(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<TupleI32VectorI32>()).cast::<TupleI32VectorI32>(),
                    TupleI32VectorI32::new_move(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type_variant(
        p1: in_place_type_t<VariantElementOfImplCorpusType>,
        args: Ptr<VariantElementOfImplCorpusType>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t::<VariantElementOfImplCorpusType>(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                {
                    let p = rt::operator_new(size_of::<VariantElementOfImplCorpusType>())
                        .cast::<VariantElementOfImplCorpusType>();
                    p.construct_move(args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::with_in_place_t_flag(
                IN_PLACE,
                false_type { _empty: 0, _of: PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()).cast::<Flag>(), args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: AnyBase::new() };
        this.copy_from(other.cast());
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { base: AnyBase::new_move(other.cast()) } }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.assign_move(Ptr::to(&mut rt::scoped(Self::new_copy(other)).0));
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        AnyBase::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { AnyBase::destroy(self); }
}

impl rt::Destroy for CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyableAny) { CopyableAny::destroy(&*this) }
}

rt::forward!(CopyableAny as NewWithZone<Ptr<CopyableAny>, false, (), (), (), false>: new(other: Ptr<CopyableAny>) -> Self = Self::new_move);

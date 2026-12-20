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

use crate::experimental::fuzztests::modules_fuzztest::{
    AssignMove, DefaultExportKind, Destroy, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec,
    New, OpKind, SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, destroy_34};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::map::MapValueString;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleFlagsFlagsU16,
    TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32Array, TupleI32I32Tuple,
    TupleI32U8U8, TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{IN_PLACE, PairStringBasicStringConstValue, exchange, in_place_t, in_place_type_t};
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8, VariantStructType,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32ElementOfImplCorpusType, VariantU32GenericKind,
};
use crate::lib::vector::{
    VectorDriverActionSpecAllocator, VectorEdgeSpecAllocator, VectorFieldTypeAllocator, VectorFuzzBinopOpAllocator,
    VectorI32Allocator, VectorModuleAllocator, VectorRecursionGroupAllocator, VectorRegexpDFAEdgeAllocator,
    VectorSourceModuleSpecAllocator, VectorStmtSpecAllocator, VectorSubTypeAllocator,
    VectorSyntheticModuleKindAllocator, VectorU16Allocator, VectorValTypeAllocator, VectorValueAllocator,
    VectorWasmType,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::simd128::Simd128;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple, VariantRefType,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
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
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_TUPLE,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4,
    TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5, TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE, TYPE_ID_F64,
    TYPE_ID_F64_TUPLE, TYPE_ID_FIELD_TYPE, TYPE_ID_FIELD_TYPE_VECTOR, TYPE_ID_FLAG, TYPE_ID_FLAGS,
    TYPE_ID_FLAG_VARIANT, TYPE_ID_FLAG_VARIANT_TUPLE, TYPE_ID_FLOAT32, TYPE_ID_FUNCTION_TYPE,
    TYPE_ID_FUNCTION_TYPE_VARIANT, TYPE_ID_FUZZ_BINOP_OP, TYPE_ID_FUZZ_BINOP_OP_VECTOR,
    TYPE_ID_FUZZ_EXT_MUL_PAIRWISE_TREE, TYPE_ID_GENERIC_KIND, TYPE_ID_GENERIC_KIND_VARIANT, TYPE_ID_I32,
    TYPE_ID_I32_ARRAY, TYPE_ID_I32_ARRAY_TUPLE, TYPE_ID_I32_LIST, TYPE_ID_I32_LIST_TUPLE, TYPE_ID_I32_SET,
    TYPE_ID_I32_SET_TUPLE, TYPE_ID_I32_TUPLE, TYPE_ID_I32_TUPLE_2, TYPE_ID_I32_TUPLE_3, TYPE_ID_I32_TUPLE_4,
    TYPE_ID_I32_VECTOR, TYPE_ID_I32_VECTOR_TUPLE, TYPE_ID_I8, TYPE_ID_I8_TUPLE, TYPE_ID_I8_TUPLE_LIST,
    TYPE_ID_I8_VARIANT, TYPE_ID_I8_VARIANT_TUPLE, TYPE_ID_I8_VARIANT_TUPLE_LIST, TYPE_ID_LIST, TYPE_ID_MODULE,
    TYPE_ID_MODULE_GRAPH_SPEC, TYPE_ID_MODULE_GRAPH_SPEC_TUPLE, TYPE_ID_MODULE_VECTOR, TYPE_ID_MODULE_VECTOR_TUPLE,
    TYPE_ID_NULLABILITY, TYPE_ID_NUM_TYPE, TYPE_ID_NUM_TYPE_VARIANT, TYPE_ID_OP_KIND, TYPE_ID_RECURSION_GROUP,
    TYPE_ID_RECURSION_GROUP_VECTOR, TYPE_ID_REF_TYPE, TYPE_ID_REGEXP_DFA_EDGE, TYPE_ID_SHARED_FLAG, TYPE_ID_SIMD128,
    TYPE_ID_SIMD128_ARRAY, TYPE_ID_SIMD128_ARRAY_2, TYPE_ID_SIMD128_ARRAY_3, TYPE_ID_SIMD128_ARRAY_TUPLE,
    TYPE_ID_SOURCE_MODULE_SPEC, TYPE_ID_SOURCE_MODULE_SPEC_VECTOR, TYPE_ID_STMT_SPEC, TYPE_ID_STMT_SPEC_VECTOR,
    TYPE_ID_STRING_BASIC_STRING, TYPE_ID_STRING_MAP, TYPE_ID_STRING_PAIR, TYPE_ID_STRING_TUPLE, TYPE_ID_STRING_TUPLE_2,
    TYPE_ID_STRING_TUPLE_3, TYPE_ID_STRING_TUPLE_4, TYPE_ID_STRING_TUPLE_5, TYPE_ID_STRING_TUPLE_LIST,
    TYPE_ID_STRING_TUPLE_LIST_TUPLE, TYPE_ID_STRUCT_TYPE, TYPE_ID_SUB_TYPE, TYPE_ID_SUB_TYPE_VECTOR,
    TYPE_ID_SYNTHETIC_MODULE_KIND, TYPE_ID_SYNTHETIC_MODULE_KIND_VECTOR, TYPE_ID_THEN_EXPORT_SPEC,
    TYPE_ID_THEN_SETTLE_KIND, TYPE_ID_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST_TUPLE,
    TYPE_ID_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST, TYPE_ID_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE,
    TYPE_ID_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST_TUPLE, TYPE_ID_U16, TYPE_ID_U16_VECTOR, TYPE_ID_U32,
    TYPE_ID_U32_TUPLE, TYPE_ID_U8, TYPE_ID_U8_ARRAY, TYPE_ID_U8_TUPLE, TYPE_ID_U8_TUPLE_LIST,
    TYPE_ID_U8_TUPLE_LIST_TUPLE, TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST, TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST_TUPLE,
    TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST_TUPLE_TUPLE, TYPE_ID_U8_VECTOR, TYPE_ID_VALUE, TYPE_ID_VALUE_DOMAIN,
    TYPE_ID_VALUE_TYPE, TYPE_ID_VALUE_VECTOR, TYPE_ID_VAL_TYPE, TYPE_ID_VAL_TYPE_VECTOR,
    TYPE_ID_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST_TUPLE, TYPE_ID_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST,
    TYPE_ID_WASM_OPCODE, TYPE_ID_WASM_OPCODE_TUPLE, TYPE_ID_WASM_OPCODE_TUPLE_2, TYPE_ID_WASM_OPCODE_TUPLE_3,
    TYPE_ID_WASM_OPCODE_TUPLE_4, TYPE_ID_WASM_OPCODE_TUPLE_5, TYPE_ID_WASM_OPCODE_TUPLE_6, TYPE_ID_WRAPPER_KIND,
    TypeId,
};

/// Base class for both implementations of Any below, and should not be used
/// directly. The caller to the constructor decides if they want a copy operation
/// or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBase {
    pub vtable: *const AnyBaseVTable,
    pub value: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyBaseVTable {
    pub type_id: *const rt::c_void,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
    pub copy: Option<unsafe fn(*mut rt::c_void) -> *mut rt::c_void>,
}

impl AnyBase {
    #[inline]
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, p2: integral_constant<bool>, value: *mut T) -> Self
    where
        T: KVTable,
    {
        Self { vtable: <T as KVTable>::value().p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type<T: Copy>(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut T,
    ) -> Self
    where
        T: KVTable_2,
    {
        Self { vtable: <T as KVTable_2>::value().p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn has<T: Copy>(this: *const Self) -> bool
    where
        T: TypeId,
    {
        Self::has_value(this) && (*(*this).vtable).type_id == *<T as TypeId>::value().p()
    }

    #[inline]
    pub unsafe fn get_as<T: Copy>(this: *mut Self) -> *mut T
    where
        T: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has::<T>(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *mut T
    }

    #[inline]
    pub unsafe fn get_as_const<T: Copy>(this: *const Self) -> *const T
    where
        T: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has::<T>(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *const T
    }

    #[inline]
    pub unsafe fn with_in_place_t_flag(p1: in_place_t, p2: integral_constant<bool>, value: *mut Flag) -> Self {
        Self { vtable: V_TABLE_FLAG.p(), value: value as *mut rt::c_void }
    }
}

pub static V_TABLE_COPYABLE_ANY_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple_2),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple_2),
});

pub static V_TABLE_F64: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_f64),
    copy: Some(AnyBase::copy_impl_f64),
});

pub static V_TABLE_I8_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_tuple_list),
    copy: Some(AnyBase::copy_impl_i8_tuple_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_5),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_5),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_3),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_3),
});

pub static V_TABLE_I32_VECTOR_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_vector_tuple),
    copy: Some(AnyBase::copy_impl_i32_vector_tuple),
});

pub static V_TABLE_STRING_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_2),
    copy: Some(AnyBase::copy_impl_string_tuple_2),
});

pub static V_TABLE_U8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8),
    copy: Some(AnyBase::copy_impl_u8),
});

pub static V_TABLE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_tuple_variant_tuple_variant_tuple_list_tuple),
        copy: Some(AnyBase::copy_impl_tuple_variant_tuple_variant_tuple_list_tuple),
    });

pub static V_TABLE_I32_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple),
    copy: Some(AnyBase::copy_impl_i32_tuple),
});

pub static V_TABLE_I8_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_variant),
    copy: Some(AnyBase::copy_impl_i8_variant),
});

pub static V_TABLE_I32_ARRAY_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_array_tuple),
    copy: Some(AnyBase::copy_impl_i32_array_tuple),
});

pub static V_TABLE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list_tuple_list_tuple),
    copy: Some(AnyBase::copy_impl_u8_tuple_list_tuple_list_tuple),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple_tuple_2),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple_tuple_2),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple_3),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple_3),
});

pub static V_TABLE_I8_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_tuple),
    copy: Some(AnyBase::copy_impl_i8_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type),
});

pub static V_TABLE_U8_TUPLE_LIST_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list_tuple_list),
    copy: Some(AnyBase::copy_impl_u8_tuple_list_tuple_list),
});

pub static V_TABLE_STRING_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_list),
    copy: Some(AnyBase::copy_impl_string_tuple_list),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_10),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_10),
});

pub static V_TABLE_I8: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8),
    copy: Some(AnyBase::copy_impl_i8),
});

pub static V_TABLE_AST_NODE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_AST_NODE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_ast_node),
    copy: Some(AnyBase::copy_impl_ast_node),
});

pub static V_TABLE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_tuple_variant_tuple_list_tuple_variant_list),
        copy: Some(AnyBase::copy_impl_tuple_variant_tuple_list_tuple_variant_list),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_11),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_11),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_list),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_list),
});

pub static V_TABLE_COPYABLE_ANY_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_list),
    copy: Some(AnyBase::copy_impl_copyable_any_list),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple_4),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple_4),
});

pub static V_TABLE_I32_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_2),
    copy: Some(AnyBase::copy_impl_i32_tuple_2),
});

pub static V_TABLE_COPYABLE_ANY_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_variant),
    copy: Some(AnyBase::copy_impl_copyable_any_variant),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple_variant),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple_variant),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_7),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_7),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_6),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_6),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant_4),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant_4),
});

pub static V_TABLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_list),
    copy: Some(AnyBase::copy_impl_list),
});

pub static V_TABLE_U32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u32),
    copy: Some(AnyBase::copy_impl_u32),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant_5),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant_5),
});

pub static V_TABLE_STRING_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple),
    copy: Some(AnyBase::copy_impl_string_tuple),
});

pub static V_TABLE_I32_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_4),
    copy: Some(AnyBase::copy_impl_i32_tuple_4),
});

pub static V_TABLE_STRING_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_list_tuple),
    copy: Some(AnyBase::copy_impl_string_tuple_list_tuple),
});

pub static V_TABLE_I32_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_list),
    copy: Some(AnyBase::copy_impl_i32_list),
});

pub static V_TABLE_I32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32),
    copy: Some(AnyBase::copy_impl_i32),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_tuple),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_tuple),
});

pub static V_TABLE_U8_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list_tuple),
    copy: Some(AnyBase::copy_impl_u8_tuple_list_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_2),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_2),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_list_2),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_list_2),
});

pub static V_TABLE_U32_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u32_tuple),
    copy: Some(AnyBase::copy_impl_u32_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_list),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_list),
});

pub static V_TABLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_variant_tuple_list_tuple_variant_tuple_list),
        copy: Some(AnyBase::copy_impl_variant_tuple_list_tuple_variant_tuple_list),
    });

pub static V_TABLE_BOOL: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_bool),
    copy: Some(AnyBase::copy_impl_bool),
});

pub static V_TABLE_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_tuple_list_tuple_variant_tuple_list_tuple),
        copy: Some(AnyBase::copy_impl_tuple_list_tuple_variant_tuple_list_tuple),
    });

pub static V_TABLE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_TUPLE_LIST_TUPLE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list_tuple_list_tuple_tuple),
    copy: Some(AnyBase::copy_impl_u8_tuple_list_tuple_list_tuple_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_tuple),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_tuple),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_list),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_list),
    });

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_BASIC_STRING.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_basic_string),
    copy: Some(AnyBase::copy_impl_string_basic_string),
});

pub static V_TABLE_COPYABLE_ANY_VARIANT_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_VARIANT_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_variant_2),
    copy: Some(AnyBase::copy_impl_copyable_any_variant_2),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_9),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_9),
});

pub static V_TABLE_FLAG_VARIANT_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG_VARIANT_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flag_variant_tuple),
    copy: Some(AnyBase::copy_impl_flag_variant_tuple),
});

pub static V_TABLE_STRING_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_5.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_5),
    copy: Some(AnyBase::copy_impl_string_tuple_3),
});

pub static V_TABLE_U8_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_ARRAY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_array),
    copy: Some(AnyBase::copy_impl_u8_array),
});

pub static V_TABLE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_tuple_variant_tuple_list_tuple_variant_tuple),
        copy: Some(AnyBase::copy_impl_tuple_variant_tuple_list_tuple_variant_tuple),
    });

pub static V_TABLE_REGEXP_DFA_EDGE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_REGEXP_DFA_EDGE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_regexp_dfa_edge),
    copy: Some(AnyBase::copy_impl_regexp_dfa_edge),
});

pub static V_TABLE_FLAG: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flag),
    copy: Some(AnyBase::copy_impl_flag),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_4),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_4),
});

pub static V_TABLE_I8_VARIANT_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_VARIANT_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_variant_tuple),
    copy: Some(AnyBase::copy_impl_i8_variant_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant_2),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant_2),
});

pub static V_TABLE_BOOL_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_bool_tuple),
    copy: Some(AnyBase::copy_impl_bool_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant),
});

pub static V_TABLE_U8_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple),
    copy: Some(AnyBase::copy_impl_u8_tuple),
});

pub static V_TABLE_U16: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u16),
    copy: Some(AnyBase::copy_impl_u16),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list),
    });

pub static V_TABLE_I32_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_list_tuple),
    copy: Some(AnyBase::copy_impl_i32_list_tuple),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple),
});

pub static V_TABLE_U8_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list),
    copy: Some(AnyBase::copy_impl_u8_tuple_list),
});

pub static V_TABLE_COPYABLE_ANY_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_list_tuple),
    copy: Some(AnyBase::copy_impl_copyable_any_list_tuple),
});

pub static V_TABLE_I8_VARIANT_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_VARIANT_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_variant_tuple_list),
    copy: Some(AnyBase::copy_impl_i8_variant_tuple_list),
});

pub static V_TABLE_U16_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u16_vector),
    copy: Some(AnyBase::copy_impl_u16_vector),
});

pub static V_TABLE_I32_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_vector),
    copy: Some(AnyBase::copy_impl_i32_vector),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant_tuple),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant_tuple),
    });

pub static V_TABLE_FLAG_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flag_variant),
    copy: Some(AnyBase::copy_impl_flag_variant),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_8),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_8),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple),
});

pub static V_TABLE_COPYABLE_ANY_TUPLE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_TUPLE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_tuple_tuple),
    copy: Some(AnyBase::copy_impl_copyable_any_tuple_tuple),
});

pub static V_TABLE_COPYABLE_ANY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any),
    copy: Some(AnyBase::copy_impl_copyable_any),
});

pub static V_TABLE_I32_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_array),
    copy: Some(AnyBase::copy_impl_i32_array),
});

pub static V_TABLE_F64_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_f64_tuple),
    copy: Some(AnyBase::copy_impl_f64_tuple),
});

pub static V_TABLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST_TUPLE: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST_TUPLE.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_variant_tuple_list_tuple_variant_list_tuple),
        copy: Some(AnyBase::copy_impl_variant_tuple_list_tuple_variant_list_tuple),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_variant_3),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_variant_3),
});

pub static V_TABLE_AST_NODE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_AST_NODE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_ast_node_tuple),
    copy: Some(AnyBase::copy_impl_ast_node_tuple),
});

pub static V_TABLE_I32_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_3),
    copy: Some(AnyBase::copy_impl_i32_tuple_3),
});

pub static V_TABLE_U8_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_vector),
    copy: Some(AnyBase::copy_impl_u8_vector),
});

impl AnyBase {
    #[inline]
    pub unsafe fn with_in_place_t_false_type_flag(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut Flag,
    ) -> Self {
        Self { vtable: V_TABLE_FLAG_2.p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_generic_kind(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut GenericKind,
    ) -> Self {
        Self { vtable: V_TABLE_GENERIC_KIND.p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_wasm_opcode(
        p1: in_place_t,
        p2: integral_constant<bool>,
        value: *mut WasmOpcode,
    ) -> Self {
        Self { vtable: V_TABLE_WASM_OPCODE.p(), value: value as *mut rt::c_void }
    }
}

pub static V_TABLE_STRING_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_4),
    copy: None,
});

pub static V_TABLE_F64_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_F64.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_f64),
    copy: None,
});

pub static V_TABLE_STMT_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STMT_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_stmt_spec),
    copy: None,
});

pub static V_TABLE_VALUE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_value),
    copy: None,
});

pub static V_TABLE_I32_VECTOR_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_vector_tuple),
    copy: None,
});

pub static V_TABLE_GENERIC_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_GENERIC_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_generic_kind),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_2),
    copy: None,
});

pub static V_TABLE_U8_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8),
    copy: None,
});

pub static V_TABLE_WRAPPER_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WRAPPER_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wrapper_kind),
    copy: None,
});

pub static V_TABLE_VAL_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VAL_TYPE_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_val_type_vector),
    copy: None,
});

pub static V_TABLE_SYNTHETIC_MODULE_KIND_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SYNTHETIC_MODULE_KIND_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_synthetic_module_kind_vector),
    copy: None,
});

pub static V_TABLE_STMT_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STMT_SPEC_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_stmt_spec_vector),
    copy: None,
});

pub static V_TABLE_EDGE_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_edge_spec),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_SPEC_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_driver_action_spec_vector),
    copy: None,
});

pub static V_TABLE_I8_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8),
    copy: None,
});

pub static V_TABLE_DEFAULT_EXPORT_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DEFAULT_EXPORT_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_default_export_kind),
    copy: None,
});

pub static V_TABLE_STRING_MAP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_MAP.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_map),
    copy: None,
});

pub static V_TABLE_MODULE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module_vector),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_5.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple_5),
    copy: None,
});

pub static V_TABLE_VALUE_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_value_type),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_7: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_2),
    copy: None,
});

pub static V_TABLE_MODULE_VECTOR_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_VECTOR_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module_vector_tuple),
    copy: None,
});

pub static V_TABLE_THEN_SETTLE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_THEN_SETTLE_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_then_settle_kind),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple_4),
    copy: None,
});

pub static V_TABLE_REF_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_REF_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_ref_type),
    copy: None,
});

pub static V_TABLE_SYNTHETIC_MODULE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SYNTHETIC_MODULE_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_synthetic_module_kind),
    copy: None,
});

pub static V_TABLE_FUNCTION_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUNCTION_TYPE_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_function_type_variant),
    copy: None,
});

pub static V_TABLE_U32_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U32.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u32),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY_3: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128_array_3),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128_array_tuple),
    copy: None,
});

pub static V_TABLE_FUZZ_BINOP_OP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_BINOP_OP.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_fuzz_binop_op),
    copy: None,
});

pub static V_TABLE_MODULE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_5: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_4),
    copy: None,
});

pub static V_TABLE_RECURSION_GROUP_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_RECURSION_GROUP_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_recursion_group_vector),
    copy: None,
});

pub static V_TABLE_VALUE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_value_vector),
    copy: None,
});

pub static V_TABLE_FUNCTION_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUNCTION_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_function_type),
    copy: None,
});

pub static V_TABLE_THEN_EXPORT_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_THEN_EXPORT_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_then_export_spec),
    copy: None,
});

pub static V_TABLE_FIELD_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FIELD_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_field_type),
    copy: None,
});

pub static V_TABLE_SIMD128: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128),
    copy: None,
});

pub static V_TABLE_I32_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_driver_action_spec),
    copy: None,
});

pub static V_TABLE_NUM_TYPE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NUM_TYPE_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_num_type_variant),
    copy: None,
});

pub static V_TABLE_FLAGS: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAGS.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flags),
    copy: None,
});

pub static V_TABLE_GENERIC_KIND_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_GENERIC_KIND_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_generic_kind_variant),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_3),
    copy: None,
});

pub static V_TABLE_FIELD_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FIELD_TYPE_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_field_type_vector),
    copy: None,
});

pub static V_TABLE_FLOAT32: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLOAT32.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_float32),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple_3),
    copy: None,
});

pub static V_TABLE_ARRAY_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ARRAY_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_array_type),
    copy: None,
});

pub static V_TABLE_BOOL_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_bool),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128_array),
    copy: None,
});

pub static V_TABLE_MODULE_GRAPH_SPEC_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_GRAPH_SPEC_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module_graph_spec_tuple),
    copy: None,
});

pub static V_TABLE_SOURCE_MODULE_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SOURCE_MODULE_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_source_module_spec),
    copy: None,
});

pub static V_TABLE_STRING_BASIC_STRING_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_BASIC_STRING.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_basic_string),
    copy: None,
});

pub static V_TABLE_RECURSION_GROUP: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_RECURSION_GROUP.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_recursion_group),
    copy: None,
});

pub static V_TABLE_STRING_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_5.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_5),
    copy: None,
});

pub static V_TABLE_U8_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_ARRAY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_array),
    copy: None,
});

pub static V_TABLE_NUM_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NUM_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_num_type),
    copy: None,
});

pub static V_TABLE_SHARED_FLAG: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SHARED_FLAG.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_shared_flag),
    copy: None,
});

pub static V_TABLE_FLAG_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flag),
    copy: None,
});

pub static V_TABLE_MODULE_GRAPH_SPEC: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_GRAPH_SPEC.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module_graph_spec),
    copy: None,
});

pub static V_TABLE_EDGE_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_SPEC_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_edge_spec_vector),
    copy: None,
});

pub static V_TABLE_FUZZ_EXT_MUL_PAIRWISE_TREE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_EXT_MUL_PAIRWISE_TREE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_fuzz_ext_mul_pairwise_tree),
    copy: None,
});

pub static V_TABLE_OP_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_OP_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_op_kind),
    copy: None,
});

pub static V_TABLE_I32_SET_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_SET_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_set_tuple),
    copy: None,
});

pub static V_TABLE_NULLABILITY: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_NULLABILITY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_nullability),
    copy: None,
});

pub static V_TABLE_SUB_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SUB_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_sub_type),
    copy: None,
});

pub static V_TABLE_SOURCE_MODULE_SPEC_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SOURCE_MODULE_SPEC_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_source_module_spec_vector),
    copy: None,
});

pub static V_TABLE_DRIVER_ACTION_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_DRIVER_ACTION_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_driver_action_kind),
    copy: None,
});

pub static V_TABLE_VALUE_DOMAIN: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VALUE_DOMAIN.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_value_domain),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple_2),
    copy: None,
});

pub static V_TABLE_EDGE_KIND: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_EDGE_KIND.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_edge_kind),
    copy: None,
});

pub static V_TABLE_SIMD128_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_ARRAY_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128_array_2),
    copy: None,
});

pub static V_TABLE_U16_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u16),
    copy: None,
});

pub static V_TABLE_VAL_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VAL_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_val_type),
    copy: None,
});

pub static V_TABLE_U16_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U16_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u16_vector),
    copy: None,
});

pub static V_TABLE_FUZZ_BINOP_OP_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FUZZ_BINOP_OP_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_fuzz_binop_op_vector),
    copy: None,
});

pub static V_TABLE_I32_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_vector),
    copy: None,
});

pub static V_TABLE_STRUCT_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRUCT_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_struct_type),
    copy: None,
});

pub static V_TABLE_STRING_PAIR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_PAIR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_pair),
    copy: None,
});

pub static V_TABLE_I32_SET: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_SET.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_set),
    copy: None,
});

pub static V_TABLE_I32_ARRAY_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_ARRAY.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_array),
    copy: None,
});

pub static V_TABLE_WASM_OPCODE_TUPLE_4: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_WASM_OPCODE_TUPLE_6.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_wasm_opcode_tuple_6),
    copy: None,
});

pub static V_TABLE_SUB_TYPE_VECTOR: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SUB_TYPE_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_sub_type_vector),
    copy: None,
});

pub static V_TABLE_I32_TUPLE_6: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I32_TUPLE_3.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i32_tuple_3),
    copy: None,
});

pub static V_TABLE_U8_VECTOR_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_VECTOR.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_vector),
    copy: None,
});

impl AnyBase {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool {
        {
            rt::temp!(t, LogMessageFatal);
            if !((*this).vtable.is_null() == (*this).value.is_null()) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    48,
                    c"(vtable_ == nullptr) == (value_ == nullptr)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<45>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Inconsistent state between value and vtable.\0"),
                ));
            }
        }
        !(*this).value.is_null()
    }

    #[inline]
    pub unsafe fn has_flag(this: *const Self) -> bool {
        Self::has_value(this) && (*(*this).vtable).type_id == *TYPE_ID_FLAG.p()
    }

    #[inline]
    pub unsafe fn get_as_regexp_dfa_edge(this: *mut Self) -> *mut VectorRegexpDFAEdgeAllocator {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has::<VectorRegexpDFAEdgeAllocator>(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *mut VectorRegexpDFAEdgeAllocator
    }

    #[inline]
    pub unsafe fn get_as_flag(this: *mut Self) -> *mut Flag {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    60,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_flag(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    61,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *mut Flag
    }

    #[inline]
    pub unsafe fn get_as_const_regexp_dfa_edge(this: *const Self) -> *const VectorRegexpDFAEdgeAllocator {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has::<VectorRegexpDFAEdgeAllocator>(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/./fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *const VectorRegexpDFAEdgeAllocator
    }

    #[inline]
    pub unsafe fn get_as_const_flag(this: *const Self) -> *const Flag {
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    67,
                    c"has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Object is empty!\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !Self::has_flag(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    68,
                    c"Has<T>()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<12>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Wrong type!\0"),
                ));
            }
        }
        (*this).value as *const Flag
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vtable: std::ptr::null::<AnyBaseVTable>(), value: std::ptr::null_mut::<rt::c_void>() }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            vtable: exchange::<*const AnyBaseVTable, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).vtable,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            value: exchange::<*mut rt::c_void, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).value,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::destroy_2(this);
        (*this).vtable = exchange::<*const AnyBaseVTable, *mut *mut rt::c_void, *mut rt::c_void>(
            &raw mut (*other).vtable,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).value = exchange::<*mut rt::c_void, *mut *mut rt::c_void, *mut rt::c_void>(
            &raw mut (*other).value,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::destroy_2(this); }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::has_value(this) {
            rt::known((*(*this).vtable).destroy)((*this).value);
        }
    }

    #[inline]
    pub unsafe fn copy_from(this: *mut Self, other: *const Self) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!Self::has_value(this) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/any.h".as_ptr(),
                    108,
                    c"!has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<33>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"CopyFrom called on a full object\0"),
                ));
            }
        }
        if Self::has_value(other) {
            (*this).vtable = (*other).vtable;
            (*this).value = rt::known((*(*this).vtable).copy)((*other).value);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value(p: *mut rt::c_void) {
        if !(p as *mut Value).is_null() {
            destroy_34(p as *mut Value);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_bool(p: *mut rt::c_void) {
        if !(p as *mut bool).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8(p: *mut rt::c_void) {
        if !(p as *mut i8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_f64(p: *mut rt::c_void) {
        if !(p as *mut f64).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value_domain(p: *mut rt::c_void) {
        if !(p as *mut Domain<Value>).is_null() {
            Domain::<Value>::destroy(p as *mut Domain<Value>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any(p: *mut rt::c_void) {
        if !(p as *mut CopyableAny).is_null() {
            CopyableAny::destroy(p as *mut CopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type(p: *mut rt::c_void) {
        if !(p as *mut ElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_ast_node(p: *mut rt::c_void) {
        if !(p as *mut ASTNode).is_null() {
            ASTNode::destroy(p as *mut ASTNode);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32(p: *mut rt::c_void) {
        if !(p as *mut i32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_array(p: *mut rt::c_void) {
        if !(p as *mut array<i32, 4>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_array(p: *mut rt::c_void) {
        if !(p as *mut array<u8, 16>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128_array(p: *mut rt::c_void) {
        if !(p as *mut array<Simd128, 2>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128_array_2(p: *mut rt::c_void) {
        if !(p as *mut array<Simd128, 3>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128_array_3(p: *mut rt::c_void) {
        if !(p as *mut array<Simd128, 4>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_list(p: *mut rt::c_void) {
        if !(p as *mut ListCopyableAny).is_null() {
            ListCopyableAny::destroy_2(p as *mut ListCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_list(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusTypeAllocator).is_null() {
            ListElementOfImplCorpusTypeAllocator::destroy(p as *mut ListElementOfImplCorpusTypeAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_list(p: *mut rt::c_void) {
        if !(p as *mut ListI32Allocator).is_null() {
            ListI32Allocator::destroy(p as *mut ListI32Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListI8TupleAllocator).is_null() {
            ListI8TupleAllocator::destroy(p as *mut ListI8TupleAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType).is_null() {
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::destroy(
                p as *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_list_2(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusTypeTupleAllocatorU8).is_null() {
            ListElementOfImplCorpusTypeTupleAllocatorU8::destroy(p as *mut ListElementOfImplCorpusTypeTupleAllocatorU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListU8TupleListTupleAllocator).is_null() {
            ListU8TupleListTupleAllocator::destroy_2(p as *mut ListU8TupleListTupleAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListString).is_null() {
            ListString::destroy_2(p as *mut ListString);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_variant_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListI8VariantTupleAllocator).is_null() {
            ListI8VariantTupleAllocator::destroy(p as *mut ListI8VariantTupleAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator).is_null() {
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator::destroy(
                p as *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant_tuple_list_tuple_variant_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListVariant).is_null() {
            ListVariant::destroy_2(p as *mut ListVariant);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator).is_null() {
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::destroy(
                p as *mut ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListU8TupleAllocator).is_null() {
            ListU8TupleAllocator::destroy(p as *mut ListU8TupleAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_tuple_list_tuple_variant_list(p: *mut rt::c_void) {
        if !(p as *mut ListTuple).is_null() {
            ListTuple::destroy(p as *mut ListTuple);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_map(p: *mut rt::c_void) {
        if !(p as *mut MapValueString).is_null() {
            MapValueString::destroy_value(p as *mut MapValueString);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_pair(p: *mut rt::c_void) {
        if !(p as *mut PairStringBasicStringConstValue).is_null() {
            PairStringBasicStringConstValue::destroy_7(p as *mut PairStringBasicStringConstValue);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_set(p: *mut rt::c_void) {
        if !(p as *mut SetI32Allocator).is_null() {
            SetI32Allocator::destroy_2(p as *mut SetI32Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_basic_string(p: *mut rt::c_void) {
        if !(p as *mut basic_string<i8>).is_null() {
            <basic_string<i8>>::destroy(p as *mut basic_string<i8>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_bool_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<i8>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_f64_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<f64>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyCopyableAnyCopyableAny_2).is_null() {
            TupleCopyableAnyCopyableAnyCopyableAny_2::destroy(p as *mut TupleCopyableAnyCopyableAnyCopyableAny_2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyCopyableAny_2).is_null() {
            TupleCopyableAnyCopyableAny_2::destroy(p as *mut TupleCopyableAnyCopyableAny_2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<CopyableAny, CopyableAny>).is_null() {
            tuple_2::<CopyableAny, CopyableAny>::destroy(p as *mut tuple_2<CopyableAny, CopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut tuple<CopyableAny>).is_null() {
            tuple::<CopyableAny>::destroy(p as *mut tuple<CopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyElementOfImplCorpusType_2).is_null() {
            TupleCopyableAnyElementOfImplCorpusType_2::destroy_2(p as *mut TupleCopyableAnyElementOfImplCorpusType_2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<ElementOfImplCorpusType, CopyableAny>).is_null() {
            tuple_2::<ElementOfImplCorpusType, CopyableAny>::destroy_2(
                p as *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeCopyableAny_2).is_null() {
            TupleElementOfImplCorpusTypeCopyableAny_2::destroy_3(p as *mut TupleElementOfImplCorpusTypeCopyableAny_2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny).is_null() {
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::destroy(
                p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_5(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny).is_null() {
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::destroy(
                p as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_6(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_7(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeU8U8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_8(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType_3).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_9(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyTupleCopyableAny).is_null() {
            TupleCopyableAnyTupleCopyableAny::destroy_4(p as *mut TupleCopyableAnyTupleCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_10(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<ElementOfImplCorpusType, u8>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_11(p: *mut rt::c_void) {
        if !(p as *mut tuple<usize>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_ast_node_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyASTNode_2).is_null() {
            TupleCopyableAnyASTNode_2::destroy(p as *mut TupleCopyableAnyASTNode_2);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleI32I32Tuple).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleI32U8U8).is_null() {
            TupleI32U8U8::destroy_5(p as *mut TupleI32U8U8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleI32U8U8Allocator).is_null() {
            TupleI32U8U8Allocator::destroy_4(p as *mut TupleI32U8U8Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut tuple<i32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_array_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleI32Array).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128_array_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleFuzzExtMulPairwiseTreeSimd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ListCopyableAny>).is_null() {
            tuple::<ListCopyableAny>::destroy(p as *mut tuple<ListCopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<ListI32Allocator, ListI32Allocator>).is_null() {
            tuple_2::<ListI32Allocator, ListI32Allocator>::destroy_3(
                p as *mut tuple_2<ListI32Allocator, ListI32Allocator>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeListU8).is_null() {
            TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(
                p as *mut TupleElementOfImplCorpusTypeListU8,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ListString>).is_null() {
            tuple::<ListString>::destroy(p as *mut tuple<ListString>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >)
            .is_null()
        {
            tuple_2::<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >::destroy_3(
                p as *mut tuple_2<
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                >,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_list_tuple_variant_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<ListVariant, ElementOfImplCorpusType>).is_null() {
            tuple_2::<ListVariant, ElementOfImplCorpusType>::destroy_4(
                p as *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_tuple_variant_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>).is_null() {
            tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(p as *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8).is_null() {
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8::destroy(
                p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant_tuple_list_tuple_variant_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ListTuple>).is_null() {
            tuple::<ListTuple>::destroy(p as *mut tuple<ListTuple>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_set_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<SetI32Allocator, SetI32Allocator>).is_null() {
            tuple_2::<SetI32Allocator, SetI32Allocator>::destroy(p as *mut tuple_2<SetI32Allocator, SetI32Allocator>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyStringBasicString).is_null() {
            TupleCopyableAnyStringBasicString::destroy(p as *mut TupleCopyableAnyStringBasicString);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleStringBasicStringString).is_null() {
            TupleStringBasicStringString::destroy(p as *mut TupleStringBasicStringString);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleFlagsFlagsU8).is_null() {
            TupleFlagsFlagsU8::destroy_5(p as *mut TupleFlagsFlagsU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut TupleFlagsFlagsU16).is_null() {
            TupleFlagsFlagsU16::destroy_5(p as *mut TupleFlagsFlagsU16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_5(p: *mut rt::c_void) {
        if !(p as *mut tuple<basic_string<i8>>).is_null() {
            tuple::<basic_string<i8>>::destroy(p as *mut tuple<basic_string<i8>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyCopyableAnyTupleCopyableAny).is_null() {
            TupleCopyableAnyCopyableAnyTupleCopyableAny::destroy_6(
                p as *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut tuple<tuple<CopyableAny>>).is_null() {
            tuple::<tuple<CopyableAny>>::destroy(p as *mut tuple<tuple<CopyableAny>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<tuple<usize>>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list_tuple_list_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<TupleElementOfImplCorpusTypeListU8>).is_null() {
            tuple::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(
                p as *mut tuple<TupleElementOfImplCorpusTypeListU8>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<VariantElementOfImplCorpusTypeI8>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_tuple_list_tuple_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleBoolElementOfImplCorpusType).is_null() {
            TupleBoolElementOfImplCorpusType::destroy_6(p as *mut TupleBoolElementOfImplCorpusType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flag_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<VariantFlag>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_vector_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<VectorI32Allocator, i32>).is_null() {
            tuple_2::<VectorI32Allocator, i32>::destroy_4(p as *mut tuple_2<VectorI32Allocator, i32>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_vector_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<VectorModuleAllocator>).is_null() {
            tuple::<VectorModuleAllocator>::destroy_module(p as *mut tuple<VectorModuleAllocator>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<u8, ElementOfImplCorpusType>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u32_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<u32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_graph_spec_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ModuleGraphSpec>).is_null() {
            tuple::<ModuleGraphSpec>::destroy(p as *mut tuple<ModuleGraphSpec>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleSimd128ArraySimd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleFloat32_2).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut tuple_2<WasmOpcode, Float32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp).is_null() {
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp::destroy_wasm_opcode(p as *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_5(p: *mut rt::c_void) {
        if !(p as *mut TupleWasmOpcodeSimd128Simd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_6(p: *mut rt::c_void) {
        if !(p as *mut TupleWasmOpcodeWasmOpcodeSimd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantElementOfImplCorpusTypeI8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantCopyableAny).is_null() {
            VariantCopyableAny::destroy(p as *mut VariantCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_variant_2(p: *mut rt::c_void) {
        if !(p as *mut VariantCopyableAnyListTuple).is_null() {
            VariantCopyableAnyListTuple::destroy(p as *mut VariantCopyableAnyListTuple);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_2(p: *mut rt::c_void) {
        if !(p as *mut VariantI32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_3(p: *mut rt::c_void) {
        if !(p as *mut VariantI8U8).is_null() {
            VariantI8U8::destroy(p as *mut VariantI8U8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_4(p: *mut rt::c_void) {
        if !(p as *mut VariantI8U16).is_null() {
            VariantI8U16::destroy(p as *mut VariantI8U16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_5(p: *mut rt::c_void) {
        if !(p as *mut VariantU32ElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantElementOfImplCorpusTypeVariantTuple).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantTupleVariantTupleVariantTupleListTuple).is_null() {
            VariantTupleVariantTupleVariantTupleListTuple::destroy(
                p as *mut VariantTupleVariantTupleVariantTupleListTuple,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_list(p: *mut rt::c_void) {
        if !(p as *mut VariantTupleListTupleVariantTupleListTuple).is_null() {
            VariantTupleListTupleVariantTupleListTuple::destroy(p as *mut VariantTupleListTupleVariantTupleListTuple);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantElementOfImplCorpusTypeTupleTuple).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flag_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantFlag).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_generic_kind_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantU32GenericKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_function_type_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantStructType).is_null() {
            VariantStructType::destroy(p as *mut VariantStructType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_num_type_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantRefType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorValueAllocator).is_null() {
            VectorValueAllocator::destroy_value(p as *mut VectorValueAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_regexp_dfa_edge(p: *mut rt::c_void) {
        if !(p as *mut VectorRegexpDFAEdgeAllocator).is_null() {
            VectorRegexpDFAEdgeAllocator::destroy(p as *mut VectorRegexpDFAEdgeAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorI32Allocator).is_null() {
            VectorI32Allocator::destroy(p as *mut VectorI32Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorWasmType).is_null() {
            VectorWasmType::destroy(p as *mut VectorWasmType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u16_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorU16Allocator).is_null() {
            VectorU16Allocator::destroy(p as *mut VectorU16Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_driver_action_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorDriverActionSpecAllocator).is_null() {
            VectorDriverActionSpecAllocator::destroy(p as *mut VectorDriverActionSpecAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_edge_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorEdgeSpecAllocator).is_null() {
            VectorEdgeSpecAllocator::destroy(p as *mut VectorEdgeSpecAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_source_module_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorSourceModuleSpecAllocator).is_null() {
            VectorSourceModuleSpecAllocator::destroy_2(p as *mut VectorSourceModuleSpecAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_stmt_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorStmtSpecAllocator).is_null() {
            VectorStmtSpecAllocator::destroy(p as *mut VectorStmtSpecAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_synthetic_module_kind_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorSyntheticModuleKindAllocator).is_null() {
            VectorSyntheticModuleKindAllocator::destroy(p as *mut VectorSyntheticModuleKindAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_fuzz_binop_op_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorFuzzBinopOpAllocator).is_null() {
            VectorFuzzBinopOpAllocator::destroy(p as *mut VectorFuzzBinopOpAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_field_type_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorFieldTypeAllocator).is_null() {
            VectorFieldTypeAllocator::destroy(p as *mut VectorFieldTypeAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorModuleAllocator).is_null() {
            VectorModuleAllocator::destroy_2(p as *mut VectorModuleAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_recursion_group_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorRecursionGroupAllocator).is_null() {
            VectorRecursionGroupAllocator::destroy_2(p as *mut VectorRecursionGroupAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_sub_type_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorSubTypeAllocator).is_null() {
            VectorSubTypeAllocator::destroy_2(p as *mut VectorSubTypeAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_val_type_vector(p: *mut rt::c_void) {
        if !(p as *mut VectorValTypeAllocator).is_null() {
            VectorValTypeAllocator::destroy(p as *mut VectorValTypeAllocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8(p: *mut rt::c_void) {
        if !(p as *mut u8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u32(p: *mut rt::c_void) {
        if !(p as *mut u32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u16(p: *mut rt::c_void) {
        if !(p as *mut u16).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_default_export_kind(p: *mut rt::c_void) {
        if !(p as *mut DefaultExportKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_driver_action_kind(p: *mut rt::c_void) {
        if !(p as *mut DriverActionKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_driver_action_spec(p: *mut rt::c_void) {
        if !(p as *mut DriverActionSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_edge_kind(p: *mut rt::c_void) {
        if !(p as *mut EdgeKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_edge_spec(p: *mut rt::c_void) {
        if !(p as *mut EdgeSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_graph_spec(p: *mut rt::c_void) {
        if !(p as *mut ModuleGraphSpec).is_null() {
            ModuleGraphSpec::destroy(p as *mut ModuleGraphSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_op_kind(p: *mut rt::c_void) {
        if !(p as *mut OpKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_source_module_spec(p: *mut rt::c_void) {
        if !(p as *mut SourceModuleSpec).is_null() {
            SourceModuleSpec::destroy(p as *mut SourceModuleSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_stmt_spec(p: *mut rt::c_void) {
        if !(p as *mut StmtSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_synthetic_module_kind(p: *mut rt::c_void) {
        if !(p as *mut SyntheticModuleKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_then_export_spec(p: *mut rt::c_void) {
        if !(p as *mut ThenExportSpec).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_then_settle_kind(p: *mut rt::c_void) {
        if !(p as *mut ThenSettleKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wrapper_kind(p: *mut rt::c_void) {
        if !(p as *mut WrapperKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flags(p: *mut rt::c_void) {
        if !(p as *mut FlagsPropertyHandlerFlags).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_shared_flag(p: *mut rt::c_void) {
        if !(p as *mut StrongAlias<SharedFlagTag, bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_float32(p: *mut rt::c_void) {
        if !(p as *mut Float32).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128(p: *mut rt::c_void) {
        if !(p as *mut Simd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flag(p: *mut rt::c_void) {
        if !(p as *mut Flag).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_fuzz_binop_op(p: *mut rt::c_void) {
        if !(p as *mut FuzzBinopOp).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_fuzz_ext_mul_pairwise_tree(p: *mut rt::c_void) {
        if !(p as *mut FuzzExtMulPairwiseTree).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_generic_kind(p: *mut rt::c_void) {
        if !(p as *mut GenericKind).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_nullability(p: *mut rt::c_void) {
        if !(p as *mut Nullability).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value_type(p: *mut rt::c_void) {
        if !(p as *mut ValueType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode(p: *mut rt::c_void) {
        if !(p as *mut WasmOpcode).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_array_type(p: *mut rt::c_void) {
        if !(p as *mut ArrayType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_field_type(p: *mut rt::c_void) {
        if !(p as *mut FieldType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_function_type(p: *mut rt::c_void) {
        if !(p as *mut FunctionType).is_null() {
            FunctionType::destroy(p as *mut FunctionType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module(p: *mut rt::c_void) {
        if !(p as *mut Module).is_null() {
            Module::destroy(p as *mut Module);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_num_type(p: *mut rt::c_void) {
        if !(p as *mut NumType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_recursion_group(p: *mut rt::c_void) {
        if !(p as *mut RecursionGroup).is_null() {
            RecursionGroup::destroy(p as *mut RecursionGroup);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_ref_type(p: *mut rt::c_void) {
        if !(p as *mut RefType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_struct_type(p: *mut rt::c_void) {
        if !(p as *mut StructType).is_null() {
            StructType::destroy(p as *mut StructType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_sub_type(p: *mut rt::c_void) {
        if !(p as *mut SubType).is_null() {
            SubType::destroy(p as *mut SubType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_val_type(p: *mut rt::c_void) {
        if !(p as *mut ValType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn copy_impl_bool(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<bool>()) as *mut bool, *(p as *mut bool)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, *(p as *mut i8)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_f64(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<f64>()) as *mut f64, *(p as *mut f64)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<CopyableAny>()) as *mut CopyableAny,
            CopyableAny::new_copy(p as *const CopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<ElementOfImplCorpusType>()) as *mut ElementOfImplCorpusType,
            *(p as *mut ElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_ast_node(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ASTNode>()) as *mut ASTNode;
        ASTNode::construct_copy(p_2, p as *const ASTNode);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, *(p as *mut i32)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_array(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<array<i32, 4>>()) as *mut array<i32, 4>, *(p as *mut array<i32, 4>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_array(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<array<u8, 16>>()) as *mut array<u8, 16>, *(p as *mut array<u8, 16>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListCopyableAny>()) as *mut ListCopyableAny;
        ListCopyableAny::construct_copy(p_2, p as *const ListCopyableAny);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusTypeAllocator>())
            as *mut ListElementOfImplCorpusTypeAllocator;
        ListElementOfImplCorpusTypeAllocator::construct_copy_element_of_impl_corpus_type(
            p_2,
            p as *const ListElementOfImplCorpusTypeAllocator,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListI32Allocator>()) as *mut ListI32Allocator;
        ListI32Allocator::construct_copy_i32(p_2, p as *const ListI32Allocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListI8TupleAllocator>()) as *mut ListI8TupleAllocator;
        ListI8TupleAllocator::construct_copy_tuple_list(p_2, p as *const ListI8TupleAllocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>())
            as *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType;
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::construct_copy(
            p_2,
            p as *const ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_list_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusTypeTupleAllocatorU8>())
            as *mut ListElementOfImplCorpusTypeTupleAllocatorU8;
        ListElementOfImplCorpusTypeTupleAllocatorU8::construct_copy_tuple_list(
            p_2,
            p as *const ListElementOfImplCorpusTypeTupleAllocatorU8,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListU8TupleListTupleAllocator>()) as *mut ListU8TupleListTupleAllocator;
        ListU8TupleListTupleAllocator::construct_copy(p_2, p as *const ListU8TupleListTupleAllocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListString>()) as *mut ListString;
        ListString::construct_copy(p_2, p as *const ListString);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_variant_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListI8VariantTupleAllocator>()) as *mut ListI8VariantTupleAllocator;
        ListI8VariantTupleAllocator::construct_copy_tuple_list(p_2, p as *const ListI8VariantTupleAllocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>())
            as *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator;
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator::construct_copy(
            p_2,
            p as *const ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_variant_tuple_list_tuple_variant_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListVariant>()) as *mut ListVariant;
        ListVariant::construct_copy(p_2, p as *const ListVariant);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_list(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>())
            as *mut ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator;
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::construct_copy(
            p_2,
            p as *const ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListU8TupleAllocator>()) as *mut ListU8TupleAllocator;
        ListU8TupleAllocator::construct_copy_tuple_list(p_2, p as *const ListU8TupleAllocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_tuple_list_tuple_variant_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListTuple>()) as *mut ListTuple;
        ListTuple::construct_copy(p_2, p as *const ListTuple);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_basic_string(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
        <basic_string<i8>>::construct_copy(p_2, p as *const basic_string<i8>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_bool_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<bool>>()) as *mut tuple<bool>, *(p as *mut tuple<bool>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<i8>>()) as *mut tuple<i8>, *(p as *mut tuple<i8>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_f64_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<f64>>()) as *mut tuple<f64>, *(p as *mut tuple<f64>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyCopyableAnyCopyableAny_2>())
                as *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
            TupleCopyableAnyCopyableAnyCopyableAny_2::new_copy(p as *const TupleCopyableAnyCopyableAnyCopyableAny_2),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyCopyableAny_2>()) as *mut TupleCopyableAnyCopyableAny_2,
            TupleCopyableAnyCopyableAny_2::new_copy(p as *const TupleCopyableAnyCopyableAny_2),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_2<CopyableAny, CopyableAny>>()) as *mut tuple_2<CopyableAny, CopyableAny>,
            tuple_2::<CopyableAny, CopyableAny>::new_copy(p as *const tuple_2<CopyableAny, CopyableAny>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<CopyableAny>>()) as *mut tuple<CopyableAny>,
            tuple::<CopyableAny>::new_copy(p as *const tuple<CopyableAny>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyElementOfImplCorpusType_2>())
                as *mut TupleCopyableAnyElementOfImplCorpusType_2,
            TupleCopyableAnyElementOfImplCorpusType_2::new_copy_element_of_impl_corpus_type(
                p as *const TupleCopyableAnyElementOfImplCorpusType_2,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_2<ElementOfImplCorpusType, CopyableAny>>())
                as *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
            tuple_2::<ElementOfImplCorpusType, CopyableAny>::new_copy_element_of_impl_corpus_type(
                p as *const tuple_2<ElementOfImplCorpusType, CopyableAny>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeCopyableAny_2>())
                as *mut TupleElementOfImplCorpusTypeCopyableAny_2,
            TupleElementOfImplCorpusTypeCopyableAny_2::new_copy_element_of_impl_corpus_type(
                p as *const TupleElementOfImplCorpusTypeCopyableAny_2,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>())
                as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_copy(
                p as *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_5(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>())
            as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny;
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::construct_copy(
            p_2,
            p as *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_6(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>())
                as *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
            *(p as *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_7(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeU8U8>()) as *mut TupleElementOfImplCorpusTypeU8U8,
            *(p as *mut TupleElementOfImplCorpusTypeU8U8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>())
                as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
            *(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType_3),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_9(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyTupleCopyableAny>()) as *mut TupleCopyableAnyTupleCopyableAny,
            TupleCopyableAnyTupleCopyableAny::new_copy_copyable_any_tuple(p as *const TupleCopyableAnyTupleCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_10(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_2<ElementOfImplCorpusType, u8>>())
                as *mut tuple_2<ElementOfImplCorpusType, u8>,
            *(p as *mut tuple_2<ElementOfImplCorpusType, u8>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_11(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<usize>>()) as *mut tuple<usize>, *(p as *mut tuple<usize>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_ast_node_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleCopyableAnyASTNode_2>()) as *mut TupleCopyableAnyASTNode_2;
        TupleCopyableAnyASTNode_2::construct_copy_ast_node(p_2, p as *const TupleCopyableAnyASTNode_2);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleI32I32Tuple>()) as *mut TupleI32I32Tuple,
            *(p as *mut TupleI32I32Tuple),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleI32U8U8>()) as *mut TupleI32U8U8;
        TupleI32U8U8::construct_copy_i32(p_2, p as *const TupleI32U8U8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleI32U8U8Allocator>()) as *mut TupleI32U8U8Allocator;
        TupleI32U8U8Allocator::construct_copy_i32(p_2, p as *const TupleI32U8U8Allocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<i32>>()) as *mut tuple<i32>, *(p as *mut tuple<i32>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_array_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<TupleI32Array>()) as *mut TupleI32Array, *(p as *mut TupleI32Array))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<ListCopyableAny>>()) as *mut tuple<ListCopyableAny>;
        tuple::<ListCopyableAny>::construct_copy(p_2, p as *const tuple<ListCopyableAny>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple_2<ListI32Allocator, ListI32Allocator>>())
            as *mut tuple_2<ListI32Allocator, ListI32Allocator>;
        tuple_2::<ListI32Allocator, ListI32Allocator>::construct_copy(
            p_2,
            p as *const tuple_2<ListI32Allocator, ListI32Allocator>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list_tuple_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeListU8>())
            as *mut TupleElementOfImplCorpusTypeListU8;
        TupleElementOfImplCorpusTypeListU8::construct_copy(p_2, p as *const TupleElementOfImplCorpusTypeListU8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<ListString>>()) as *mut tuple<ListString>;
        tuple::<ListString>::construct_copy(p_2, p as *const tuple<ListString>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
        >())
            as *mut tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >;
        tuple_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >::construct_copy(
            p_2,
            p as *const tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_list_tuple_variant_tuple_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple_2<ListVariant, ElementOfImplCorpusType>>())
            as *mut tuple_2<ListVariant, ElementOfImplCorpusType>;
        tuple_2::<ListVariant, ElementOfImplCorpusType>::construct_copy_tuple(
            p_2,
            p as *const tuple_2<ListVariant, ElementOfImplCorpusType>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_tuple_variant_tuple_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>())
            as *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>;
        tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::construct_copy(
            p_2,
            p as *const tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>())
            as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8;
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8::construct_copy(
            p_2,
            p as *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_variant_tuple_list_tuple_variant_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<ListTuple>>()) as *mut tuple<ListTuple>;
        tuple::<ListTuple>::construct_copy(p_2, p as *const tuple<ListTuple>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 =
            rt::operator_new(size_of::<TupleCopyableAnyStringBasicString>()) as *mut TupleCopyableAnyStringBasicString;
        TupleCopyableAnyStringBasicString::construct_copy_string(p_2, p as *const TupleCopyableAnyStringBasicString);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleStringBasicStringString>()) as *mut TupleStringBasicStringString;
        TupleStringBasicStringString::construct_copy(p_2, p as *const TupleStringBasicStringString);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<basic_string<i8>>>()) as *mut tuple<basic_string<i8>>;
        tuple::<basic_string<i8>>::construct_copy(p_2, p as *const tuple<basic_string<i8>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyCopyableAnyTupleCopyableAny>())
                as *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
            TupleCopyableAnyCopyableAnyTupleCopyableAny::new_copy_copyable_any(
                p as *const TupleCopyableAnyCopyableAnyTupleCopyableAny,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<tuple<CopyableAny>>>()) as *mut tuple<tuple<CopyableAny>>,
            tuple::<tuple<CopyableAny>>::new_copy(p as *const tuple<tuple<CopyableAny>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<tuple<usize>>>()) as *mut tuple<tuple<usize>>,
            *(p as *mut tuple<tuple<usize>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list_tuple_list_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<TupleElementOfImplCorpusTypeListU8>>())
            as *mut tuple<TupleElementOfImplCorpusTypeListU8>;
        tuple::<TupleElementOfImplCorpusTypeListU8>::construct_copy(
            p_2,
            p as *const tuple<TupleElementOfImplCorpusTypeListU8>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_tuple(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(
                size_of::<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>(),
            ) as *mut TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            *(p as *mut TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<VariantElementOfImplCorpusTypeI8>>())
                as *mut tuple<VariantElementOfImplCorpusTypeI8>,
            *(p as *mut tuple<VariantElementOfImplCorpusTypeI8>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>())
                as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            *(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<VariantElementOfImplCorpusTypeVariantTuple>>())
                as *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            *(p as *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_tuple_list_tuple_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 =
            rt::operator_new(size_of::<TupleBoolElementOfImplCorpusType>()) as *mut TupleBoolElementOfImplCorpusType;
        TupleBoolElementOfImplCorpusType::construct_copy_element_of_impl_corpus_type(
            p_2,
            p as *const TupleBoolElementOfImplCorpusType,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>())
                as *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
            *(p as *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_flag_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<VariantFlag>>()) as *mut tuple<VariantFlag>,
            *(p as *mut tuple<VariantFlag>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_vector_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 =
            rt::operator_new(size_of::<tuple_2<VectorI32Allocator, i32>>()) as *mut tuple_2<VectorI32Allocator, i32>;
        tuple_2::<VectorI32Allocator, i32>::construct_copy_tuple(p_2, p as *const tuple_2<VectorI32Allocator, i32>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_2<u8, ElementOfImplCorpusType>>())
                as *mut tuple_2<u8, ElementOfImplCorpusType>,
            *(p as *mut tuple_2<u8, ElementOfImplCorpusType>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u32_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple<u32>>()) as *mut tuple<u32>, *(p as *mut tuple<u32>))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<VariantElementOfImplCorpusTypeI8>()) as *mut VariantElementOfImplCorpusTypeI8,
            *(p as *mut VariantElementOfImplCorpusTypeI8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantCopyableAny>()) as *mut VariantCopyableAny;
        VariantCopyableAny::construct_copy(p_2, p as *const VariantCopyableAny);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_variant_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantCopyableAnyListTuple>()) as *mut VariantCopyableAnyListTuple;
        VariantCopyableAnyListTuple::construct_copy(p_2, p as *const VariantCopyableAnyListTuple);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<VariantElementOfImplCorpusTypeElementOfImplCorpusType>())
                as *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            *(p as *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<VariantI32>()) as *mut VariantI32, *(p as *mut VariantI32))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_3(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantI8U8>()) as *mut VariantI8U8;
        VariantI8U8::construct_copy(p_2, p as *const VariantI8U8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_4(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantI8U16>()) as *mut VariantI8U16;
        VariantI8U16::construct_copy(p_2, p as *const VariantI8U16);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_5(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<VariantU32ElementOfImplCorpusType>()) as *mut VariantU32ElementOfImplCorpusType,
            *(p as *mut VariantU32ElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<VariantElementOfImplCorpusTypeVariantTuple>())
                as *mut VariantElementOfImplCorpusTypeVariantTuple,
            *(p as *mut VariantElementOfImplCorpusTypeVariantTuple),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_list_tuple_variant(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantTupleVariantTupleVariantTupleListTuple>())
            as *mut VariantTupleVariantTupleVariantTupleListTuple;
        VariantTupleVariantTupleVariantTupleListTuple::construct_copy(
            p_2,
            p as *const VariantTupleVariantTupleVariantTupleListTuple,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantTupleListTupleVariantTupleListTuple>())
            as *mut VariantTupleListTupleVariantTupleListTuple;
        VariantTupleListTupleVariantTupleListTuple::construct_copy(
            p_2,
            p as *const VariantTupleListTupleVariantTupleListTuple,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_tuple_variant(
        p: *mut rt::c_void,
    ) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<VariantElementOfImplCorpusTypeTupleTuple>())
                as *mut VariantElementOfImplCorpusTypeTupleTuple,
            *(p as *mut VariantElementOfImplCorpusTypeTupleTuple),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_flag_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<VariantFlag>()) as *mut VariantFlag, *(p as *mut VariantFlag))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_regexp_dfa_edge(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VectorRegexpDFAEdgeAllocator>()) as *mut VectorRegexpDFAEdgeAllocator;
        VectorRegexpDFAEdgeAllocator::construct_copy(p_2, p as *const VectorRegexpDFAEdgeAllocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VectorI32Allocator>()) as *mut VectorI32Allocator;
        VectorI32Allocator::construct_copy(p_2, p as *const VectorI32Allocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VectorWasmType>()) as *mut VectorWasmType;
        VectorWasmType::construct_copy_vector(p_2, p as *const VectorWasmType);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u16_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VectorU16Allocator>()) as *mut VectorU16Allocator;
        VectorU16Allocator::construct_copy(p_2, p as *const VectorU16Allocator);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u8>()) as *mut u8, *(p as *mut u8)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u32(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u32>()) as *mut u32, *(p as *mut u32)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u16(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<u16>()) as *mut u16, *(p as *mut u16)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_flag(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, *(p as *mut Flag)) as *mut rt::c_void
    }
}

pub trait KVTable: Sized {
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable>;
}

impl KVTable for TupleCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE_3 }
}

impl KVTable for f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_F64 }
}

impl KVTable for ListI8TupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_TUPLE_LIST }
}

impl KVTable for VariantElementOfImplCorpusTypeVariantTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT }
}

impl KVTable for TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11 }
}

impl KVTable for tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE
    }
}

impl KVTable for TupleElementOfImplCorpusTypeCopyableAny_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8 }
}

impl KVTable for tuple_2<VectorI32Allocator, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_VECTOR_TUPLE }
}

impl KVTable for TupleStringBasicStringString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_2 }
}

impl KVTable for u8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8 }
}

impl KVTable for tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST_TUPLE }
}

impl KVTable for TupleI32I32Tuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_2 }
}

impl KVTable for VariantElementOfImplCorpusTypeI8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_VARIANT }
}

impl KVTable for TupleI32Array {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_ARRAY_TUPLE }
}

impl KVTable for TupleElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE }
}

impl KVTable for tuple<tuple<CopyableAny>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE_TUPLE }
}

impl KVTable for tuple_2<CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE_2 }
}

impl KVTable for tuple<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_TUPLE }
}

impl KVTable for ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE }
}

impl KVTable for ListU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE_LIST_TUPLE_LIST }
}

impl KVTable for ListString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_LIST }
}

impl KVTable for tuple_2<ElementOfImplCorpusType, u8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2 }
}

impl KVTable for i8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8 }
}

impl KVTable for ASTNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_AST_NODE }
}

impl KVTable for ListTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST }
}

impl KVTable for tuple<usize> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE }
}

impl KVTable for ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2 }
}

impl KVTable for ListCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_LIST }
}

impl KVTable for tuple<CopyableAny> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE }
}

impl KVTable for TupleI32U8U8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_4 }
}

impl KVTable for VariantCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_VARIANT }
}

impl KVTable for VariantTupleVariantTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT
    }
}

impl KVTable for TupleElementOfImplCorpusTypeU8U8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7 }
}

impl KVTable for TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4 }
}

impl KVTable for VariantI8U16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5 }
}

impl KVTable for VariantTupleListTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_LIST }
}

impl KVTable for u32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U32 }
}

impl KVTable for VariantU32ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2 }
}

impl KVTable for TupleCopyableAnyStringBasicString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_3 }
}

impl KVTable for tuple<i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE }
}

impl KVTable for tuple<ListString> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_LIST_TUPLE }
}

impl KVTable for ListI32Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_LIST }
}

impl KVTable for i32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32 }
}

impl KVTable for tuple<tuple<usize>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE }
}

impl KVTable for TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE_LIST_TUPLE }
}

impl KVTable for tuple_2<ElementOfImplCorpusType, CopyableAny> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5 }
}

impl KVTable for ListElementOfImplCorpusTypeTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST }
}

impl KVTable for tuple<u32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U32_TUPLE }
}

impl KVTable for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT
    }
}

impl KVTable for ListElementOfImplCorpusTypeAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST }
}

impl KVTable for ListVariant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST }
}

impl KVTable for bool {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_BOOL }
}

impl KVTable for tuple_2<ListVariant, ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST_TUPLE }
}

impl KVTable for tuple<TupleElementOfImplCorpusTypeListU8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE_TUPLE }
}

impl KVTable for TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_TUPLE
    }
}

impl KVTable for ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST
    }
}

impl KVTable for basic_string<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_BASIC_STRING }
}

impl KVTable for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_VARIANT_2 }
}

impl KVTable for TupleCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9 }
}

impl KVTable for tuple<VariantFlag> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FLAG_VARIANT_TUPLE }
}

impl KVTable for tuple<basic_string<i8>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE }
}

impl KVTable for array<u8, 16> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_ARRAY }
}

impl KVTable for TupleBoolElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE }
}

impl KVTable for VectorRegexpDFAEdgeAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_REGEXP_DFA_EDGE }
}

impl KVTable
    for tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE
    }
}

impl KVTable for TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10 }
}

impl KVTable for tuple<VariantElementOfImplCorpusTypeI8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_VARIANT_TUPLE }
}

impl KVTable for VariantI32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT }
}

impl KVTable for tuple<bool> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_BOOL_TUPLE }
}

impl KVTable for tuple<VariantElementOfImplCorpusTypeVariantTuple> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE }
}

impl KVTable for VariantElementOfImplCorpusTypeElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3 }
}

impl KVTable for tuple_2<u8, ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE }
}

impl KVTable for u16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U16 }
}

impl KVTable for ListElementOfImplCorpusTypeTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> {
        &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST
    }
}

impl KVTable for tuple_2<ListI32Allocator, ListI32Allocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_LIST_TUPLE }
}

impl KVTable for TupleCopyableAnyCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE_4 }
}

impl KVTable for ListU8TupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_TUPLE_LIST }
}

impl KVTable for tuple<ListCopyableAny> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_LIST_TUPLE }
}

impl KVTable for ListI8VariantTupleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_VARIANT_TUPLE_LIST }
}

impl KVTable for VectorU16Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U16_VECTOR }
}

impl KVTable for VectorI32Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_VECTOR }
}

impl KVTable for TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE }
}

impl KVTable for VariantFlag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FLAG_VARIANT }
}

impl KVTable for TupleElementOfImplCorpusTypeElementOfImplCorpusType_3 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3 }
}

impl KVTable for TupleCopyableAnyElementOfImplCorpusType_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6 }
}

impl KVTable for TupleCopyableAnyCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY_TUPLE_TUPLE_2 }
}

impl KVTable for CopyableAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_COPYABLE_ANY }
}

impl KVTable for array<i32, 4> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_ARRAY }
}

impl KVTable for tuple<f64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_F64_TUPLE }
}

impl KVTable for tuple<ListTuple> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST_TUPLE }
}

impl KVTable for VariantI8U8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4 }
}

impl KVTable for TupleCopyableAnyASTNode_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_AST_NODE_TUPLE }
}

impl KVTable for TupleI32U8U8Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_3 }
}

impl KVTable for VectorWasmType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_VECTOR }
}

pub trait KVTable_2: Sized {
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable>;
}

impl KVTable_2 for TupleFlagsFlagsU16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_7 }
}

impl KVTable_2 for f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_F64_2 }
}

impl KVTable_2 for StmtSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STMT_SPEC }
}

impl KVTable_2 for Value {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VALUE }
}

impl KVTable_2 for tuple_2<VectorI32Allocator, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_VECTOR_TUPLE_2 }
}

impl KVTable_2 for TupleStringBasicStringString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_5 }
}

impl KVTable_2 for u8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_2 }
}

impl KVTable_2 for WrapperKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WRAPPER_KIND }
}

impl KVTable_2 for VectorValTypeAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VAL_TYPE_VECTOR }
}

impl KVTable_2 for VectorSyntheticModuleKindAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SYNTHETIC_MODULE_KIND_VECTOR }
}

impl KVTable_2 for VectorStmtSpecAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STMT_SPEC_VECTOR }
}

impl KVTable_2 for EdgeSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_EDGE_SPEC }
}

impl KVTable_2 for VectorDriverActionSpecAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_DRIVER_ACTION_SPEC_VECTOR }
}

impl KVTable_2 for i8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I8_2 }
}

impl KVTable_2 for DefaultExportKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_DEFAULT_EXPORT_KIND }
}

impl KVTable_2 for MapValueString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_MAP }
}

impl KVTable_2 for VectorModuleAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_MODULE_VECTOR }
}

impl KVTable_2 for TupleWasmOpcodeSimd128Simd128 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE_5 }
}

impl KVTable_2 for ValueType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VALUE_TYPE }
}

impl KVTable_2 for TupleI32U8U8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_7 }
}

impl KVTable_2 for tuple<VectorModuleAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_MODULE_VECTOR_TUPLE }
}

impl KVTable_2 for ThenSettleKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_THEN_SETTLE_KIND }
}

impl KVTable_2 for TupleSimd128ArraySimd128 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE_3 }
}

impl KVTable_2 for TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE_6 }
}

impl KVTable_2 for RefType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_REF_TYPE }
}

impl KVTable_2 for SyntheticModuleKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SYNTHETIC_MODULE_KIND }
}

impl KVTable_2 for VariantStructType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FUNCTION_TYPE_VARIANT }
}

impl KVTable_2 for u32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U32_2 }
}

impl KVTable_2 for array<Simd128, 4> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SIMD128_ARRAY_3 }
}

impl KVTable_2 for TupleFuzzExtMulPairwiseTreeSimd128 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SIMD128_ARRAY_TUPLE }
}

impl KVTable_2 for FuzzBinopOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FUZZ_BINOP_OP }
}

impl KVTable_2 for Module {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_MODULE }
}

impl KVTable_2 for tuple<i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_5 }
}

impl KVTable_2 for VectorRecursionGroupAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_RECURSION_GROUP_VECTOR }
}

impl KVTable_2 for VectorValueAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VALUE_VECTOR }
}

impl KVTable_2 for FunctionType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FUNCTION_TYPE }
}

impl KVTable_2 for ThenExportSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_THEN_EXPORT_SPEC }
}

impl KVTable_2 for FieldType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FIELD_TYPE }
}

impl KVTable_2 for Simd128 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SIMD128 }
}

impl KVTable_2 for i32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_2 }
}

impl KVTable_2 for DriverActionSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_DRIVER_ACTION_SPEC }
}

impl KVTable_2 for VariantRefType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_NUM_TYPE_VARIANT }
}

impl KVTable_2 for FlagsPropertyHandlerFlags {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FLAGS }
}

impl KVTable_2 for VariantU32GenericKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_GENERIC_KIND_VARIANT }
}

impl KVTable_2 for TupleFlagsFlagsU8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_6 }
}

impl KVTable_2 for VectorFieldTypeAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FIELD_TYPE_VECTOR }
}

impl KVTable_2 for Float32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FLOAT32 }
}

impl KVTable_2 for tuple_2<WasmOpcode, Float32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE }
}

impl KVTable_2 for ArrayType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_ARRAY_TYPE }
}

impl KVTable_2 for bool {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_BOOL_2 }
}

impl KVTable_2 for array<Simd128, 2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SIMD128_ARRAY }
}

impl KVTable_2 for tuple<ModuleGraphSpec> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_MODULE_GRAPH_SPEC_TUPLE }
}

impl KVTable_2 for SourceModuleSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SOURCE_MODULE_SPEC }
}

impl KVTable_2 for basic_string<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_BASIC_STRING_2 }
}

impl KVTable_2 for RecursionGroup {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_RECURSION_GROUP }
}

impl KVTable_2 for tuple<basic_string<i8>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_TUPLE_4 }
}

impl KVTable_2 for array<u8, 16> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_ARRAY_2 }
}

impl KVTable_2 for NumType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_NUM_TYPE }
}

impl KVTable_2 for StrongAlias<SharedFlagTag, bool> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SHARED_FLAG }
}

impl KVTable_2 for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_MODULE_GRAPH_SPEC }
}

impl KVTable_2 for VectorEdgeSpecAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_EDGE_SPEC_VECTOR }
}

impl KVTable_2 for FuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FUZZ_EXT_MUL_PAIRWISE_TREE }
}

impl KVTable_2 for OpKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_OP_KIND }
}

impl KVTable_2 for tuple_2<SetI32Allocator, SetI32Allocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_SET_TUPLE }
}

impl KVTable_2 for Nullability {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_NULLABILITY }
}

impl KVTable_2 for SubType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SUB_TYPE }
}

impl KVTable_2 for VectorSourceModuleSpecAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SOURCE_MODULE_SPEC_VECTOR }
}

impl KVTable_2 for DriverActionKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_DRIVER_ACTION_KIND }
}

impl KVTable_2 for Domain<Value> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VALUE_DOMAIN }
}

impl KVTable_2 for TupleFloat32_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE_2 }
}

impl KVTable_2 for EdgeKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_EDGE_KIND }
}

impl KVTable_2 for array<Simd128, 3> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SIMD128_ARRAY_2 }
}

impl KVTable_2 for u16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U16_2 }
}

impl KVTable_2 for ValType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_VAL_TYPE }
}

impl KVTable_2 for VectorU16Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U16_VECTOR_2 }
}

impl KVTable_2 for VectorFuzzBinopOpAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_FUZZ_BINOP_OP_VECTOR }
}

impl KVTable_2 for VectorI32Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_VECTOR_2 }
}

impl KVTable_2 for StructType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRUCT_TYPE }
}

impl KVTable_2 for PairStringBasicStringConstValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_STRING_PAIR }
}

impl KVTable_2 for SetI32Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_SET }
}

impl KVTable_2 for array<i32, 4> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_ARRAY_2 }
}

impl KVTable_2 for TupleWasmOpcodeWasmOpcodeSimd128 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_WASM_OPCODE_TUPLE_4 }
}

impl KVTable_2 for VectorSubTypeAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_SUB_TYPE_VECTOR }
}

impl KVTable_2 for TupleI32U8U8Allocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_I32_TUPLE_6 }
}

impl KVTable_2 for VectorWasmType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable> { &V_TABLE_U8_VECTOR_2 }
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

impl MoveOnlyAny {
    #[inline]
    pub unsafe fn with_in_place_type_t_value(p1: in_place_type_t<Value>, args: *mut Value) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<Value>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p = rt::operator_new(size_of::<Value>()) as *mut Value;
                    construct_move_value(p, args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t<T: Copy>(p1: in_place_type_t<T>, args: T) -> Self
    where
        T: KVTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_2<T: Copy, U: Copy>(p1: in_place_type_t<T>, args: U) -> Self
    where
        T: KVTable_2 + ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p = rt::operator_new(size_of::<T>()) as *mut T;
                    <T as ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(p, args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_move<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: KVTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_move_2<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: KVTable_2 + New<*mut T, false, (), (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()) as *mut T,
                    <T as New<*mut T, false, (), (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_flag(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_generic_kind(p1: in_place_type_t<u32>, args: GenericKind) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_generic_kind(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<GenericKind>()) as *mut GenericKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_wasm_opcode(p1: in_place_type_t<u32>, args: WasmOpcode) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_wasm_opcode(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<WasmOpcode>()) as *mut WasmOpcode, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: AnyBase::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        AnyBase::assign_move(this as *mut AnyBase, other as *mut AnyBase);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AnyBase::destroy(this as *mut AnyBase); }
}

impl rt::Destroy for MoveOnlyAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveOnlyAny) { MoveOnlyAny::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for MoveOnlyAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MoveOnlyAny::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyableAny {
    pub base: AnyBase,
}

impl CopyableAny {
    #[inline]
    pub unsafe fn new<T: Copy>(p1: in_place_type_t<T>, args: T) -> Self
    where
        T: KVTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: KVTable + New<*mut T, false, (), (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()) as *mut T,
                    <T as New<*mut T, false, (), (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: KVTable + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p = rt::operator_new(size_of::<T>()) as *mut T;
                    <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(p, args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn new_4<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: KVTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::with_in_place_t_flag(
                IN_PLACE,
                integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self { base: AnyBase::new() };
        AnyBase::copy_from(&raw mut this as *mut AnyBase, other as *const AnyBase);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self { Self { base: AnyBase::new_move(other as *mut AnyBase) } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        Self::assign_move(this, &mut rt::scoped(Self::new_copy(other)).0);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        AnyBase::assign_move(this as *mut AnyBase, other as *mut AnyBase);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AnyBase::destroy(this as *mut AnyBase); }
}

impl rt::Destroy for CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyableAny) { CopyableAny::destroy(this) }
}

impl New<*const CopyableAny, false, (), (), (), false> for CopyableAny {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { CopyableAny::new_copy(other) }
}

impl New<*mut CopyableAny, false, (), (), (), false> for CopyableAny {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { CopyableAny::new_move(other) }
}

impl AssignMove<*const CopyableAny, (), ()> for CopyableAny {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *const Self) -> *mut Self { CopyableAny::assign(this, other) }
}

impl AssignMove<*mut CopyableAny, (), ()> for CopyableAny {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { CopyableAny::assign_move(this, other) }
}

impl Destroy<(), (), (), 0, 0, 0> for CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyableAny::destroy(this) }
}

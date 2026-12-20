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
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_move_value, construct_with_file_and_failure_msg, dispose_33};
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleList, TupleListList, TupleSimd128ArraySimd128,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_13, tuple_1_3, tuple_1_4, tuple_1_5, tuple_4,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{IN_PLACE, exchange, in_place_t, in_place_type_t, pair};
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantNumType,
    VariantVariant, __traits_2, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::heap::memory_pool::ConstructMove;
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
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, p2: false_type, value: *mut T) -> Self
    where
        T: VTable,
    {
        Self { vtable: <T as VTable>::value().p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type<T: Copy>(p1: in_place_t, p2: false_type, value: *mut T) -> Self
    where
        T: VTable_2,
    {
        Self { vtable: <T as VTable_2>::value().p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn has<T: Copy>(this: *const Self) -> bool
    where
        T: TypeId,
    {
        Self::has_value(this) && (*(*this).vtable).type_id == *<T as TypeId>::value().p()
    }

    #[inline]
    pub unsafe fn get_as_mut<T: Copy>(this: *mut Self) -> *mut T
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
    pub unsafe fn get_as<T: Copy>(this: *const Self) -> *const T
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
    pub unsafe fn with_in_place_t_flag(p1: in_place_t, p2: false_type, value: *mut Flag) -> Self {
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

pub static V_TABLE_I8_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_list_tuple),
    copy: Some(AnyBase::copy_impl_i8_list_tuple),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_7),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_7),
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

pub static V_TABLE_TUPLE_VARIANT_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_tuple_variant_variant),
    copy: Some(AnyBase::copy_impl_tuple_variant_variant),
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

pub static V_TABLE_U8_TUPLE_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list_2),
    copy: Some(AnyBase::copy_impl_u8_tuple_list_2),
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

pub static V_TABLE_I8_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_tuple_tuple),
    copy: Some(AnyBase::copy_impl_i8_tuple_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type),
});

pub static V_TABLE_U8_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_list_tuple),
    copy: Some(AnyBase::copy_impl_u8_list_tuple),
});

pub static V_TABLE_STRING_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_list),
    copy: Some(AnyBase::copy_impl_string_list),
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

pub static V_TABLE_TUPLE_VARIANT_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_tuple_variant_list),
    copy: Some(AnyBase::copy_impl_tuple_variant_list),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_5),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_5),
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

pub static V_TABLE_STRING_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_STRING_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_string_tuple_list),
    copy: Some(AnyBase::copy_impl_string_tuple_list),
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

pub static V_TABLE_U8_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_list),
    copy: Some(AnyBase::copy_impl_u8_tuple_list),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_6),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_6),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_list),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_list),
});

pub static V_TABLE_VARIANT_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VARIANT_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_variant_tuple),
    copy: Some(AnyBase::copy_impl_variant_tuple),
});

pub static V_TABLE_BOOL: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_BOOL.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_bool),
    copy: Some(AnyBase::copy_impl_bool),
});

pub static V_TABLE_TUPLE_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_tuple_list),
    copy: Some(AnyBase::copy_impl_tuple_list),
});

pub static V_TABLE_U8_TUPLE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_TUPLE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_tuple_tuple),
    copy: Some(AnyBase::copy_impl_u8_tuple_tuple),
});

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_9),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_9),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_8),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_8),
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

pub static V_TABLE_FLAG_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_FLAG_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_flag_tuple),
    copy: Some(AnyBase::copy_impl_flag_tuple),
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

pub static V_TABLE_TUPLE_VARIANT_LIST_2: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_TUPLE_VARIANT_LIST_2.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_tuple_variant_list_2),
    copy: Some(AnyBase::copy_impl_tuple_variant_list_2),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_4),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_4),
    });

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_4),
    copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_4),
});

pub static V_TABLE_I8_TUPLE_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_TUPLE_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_tuple_variant),
    copy: Some(AnyBase::copy_impl_i8_tuple_variant),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_2),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_2),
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

pub static V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3: rt::Const<AnyBaseVTable> =
    rt::Const::new(AnyBaseVTable {
        type_id: TYPE_ID_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3.p() as *const rt::c_void,
        destroy: Some(AnyBase::destroy_impl_element_of_impl_corpus_type_tuple_variant_3),
        copy: Some(AnyBase::copy_impl_element_of_impl_corpus_type_tuple_variant_3),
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

pub static V_TABLE_U8_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_U8_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_u8_list),
    copy: Some(AnyBase::copy_impl_u8_list),
});

pub static V_TABLE_COPYABLE_ANY_LIST_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_COPYABLE_ANY_LIST_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_copyable_any_list_tuple),
    copy: Some(AnyBase::copy_impl_copyable_any_list_tuple),
});

pub static V_TABLE_I8_LIST_VARIANT: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_I8_LIST_VARIANT.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_i8_list_variant),
    copy: Some(AnyBase::copy_impl_i8_list_variant),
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

pub static V_TABLE_VARIANT_LIST: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_VARIANT_LIST.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_variant_list),
    copy: Some(AnyBase::copy_impl_variant_list),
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
    pub unsafe fn with_in_place_t_false_type_flag(p1: in_place_t, p2: false_type, value: *mut Flag) -> Self {
        Self { vtable: V_TABLE_FLAG_2.p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_generic_kind(
        p1: in_place_t,
        p2: false_type,
        value: *mut GenericKind,
    ) -> Self {
        Self { vtable: V_TABLE_GENERIC_KIND.p(), value: value as *mut rt::c_void }
    }

    #[inline]
    pub unsafe fn with_in_place_t_false_type_wasm_opcode(
        p1: in_place_t,
        p2: false_type,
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

pub static V_TABLE_MODULE_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_MODULE_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_module_tuple),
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

pub static V_TABLE_SIMD128_TUPLE: rt::Const<AnyBaseVTable> = rt::Const::new(AnyBaseVTable {
    type_id: TYPE_ID_SIMD128_TUPLE.p() as *const rt::c_void,
    destroy: Some(AnyBase::destroy_impl_simd128_tuple),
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
    pub unsafe fn get_as_mut_regexp_dfa_edge(this: *mut Self) -> *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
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
            if !Self::has::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>(this) {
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
        (*this).value as *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>
    }

    #[inline]
    pub unsafe fn get_as_mut_flag(this: *mut Self) -> *mut Flag {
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
    pub unsafe fn get_as_regexp_dfa_edge(this: *const Self) -> *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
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
            if !Self::has::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>(this) {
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
        (*this).value as *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>
    }

    #[inline]
    pub unsafe fn get_as_flag(this: *const Self) -> *const Flag {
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
        Self::dispose(this);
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
    pub unsafe fn destroy(this: *mut Self) { Self::dispose(this); }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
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
            dispose_33(p as *mut Value);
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
        if !(p as *mut list<CopyableAny, allocator<CopyableAny>>).is_null() {
            list::<CopyableAny, allocator<CopyableAny>>::destroy_2(p as *mut list<CopyableAny, allocator<CopyableAny>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_list(p: *mut rt::c_void) {
        if !(p as *mut list<ElementOfImplCorpusType, allocator<usize>>).is_null() {
            list::<ElementOfImplCorpusType, allocator<usize>>::destroy(
                p as *mut list<ElementOfImplCorpusType, allocator<usize>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_list(p: *mut rt::c_void) {
        if !(p as *mut list<i32, allocator<i32>>).is_null() {
            list::<i32, allocator<i32>>::destroy(p as *mut list<i32, allocator<i32>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut list<TupleI8, allocator<TupleI8>>).is_null() {
            list::<TupleI8, allocator<TupleI8>>::destroy(p as *mut list<TupleI8, allocator<TupleI8>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut ListElementOfImplCorpusType).is_null() {
            ListElementOfImplCorpusType::destroy(p as *mut ListElementOfImplCorpusType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_list_2(p: *mut rt::c_void) {
        if !(p as *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>).is_null() {
            list::<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>::destroy(
                p as *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>).is_null() {
            list::<TupleU8ListU8, allocator<TupleU8ListU8>>::destroy_2(
                p as *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_list(p: *mut rt::c_void) {
        if !(p as *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>).is_null()
        {
            list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::destroy_2(
                p as *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_list_variant(p: *mut rt::c_void) {
        if !(p as *mut list<TupleI8Variant, allocator<TupleI8Variant>>).is_null() {
            list::<TupleI8Variant, allocator<TupleI8Variant>>::destroy(
                p as *mut list<TupleI8Variant, allocator<TupleI8Variant>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_3(p: *mut rt::c_void) {
        if !(p as *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>)
            .is_null()
        {
            list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::destroy(
                p as *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut list<
            TupleElementOfImplCorpusTypeVariantList,
            allocator<TupleElementOfImplCorpusTypeVariantList>,
        >)
            .is_null()
        {
            list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_2(p as *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_8(p: *mut rt::c_void) {
        if !(p as *mut list<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >)
            .is_null()
        {
            list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::destroy(p as *mut list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_list(p: *mut rt::c_void) {
        if !(p as *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>).is_null() {
            list::<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>::destroy(
                p as *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_list(p: *mut rt::c_void) {
        if !(p as *mut list<VariantVariant, allocator<VariantVariant>>).is_null() {
            list::<VariantVariant, allocator<VariantVariant>>::destroy_2(
                p as *mut list<VariantVariant, allocator<VariantVariant>>,
            );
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
        if !(p as *mut pair<string, Value>).is_null() {
            pair::<string, Value>::destroy_4(p as *mut pair<string, Value>);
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
        if !(p as *mut string).is_null() {
            string::destroy(p as *mut string);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_bool_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleBool).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleI8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_f64_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleF64).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>).is_null() {
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::destroy(
                p as *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut tuple<CopyableAny, CopyableAny, CopyableAny>).is_null() {
            tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(
                p as *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyCopyableAny).is_null() {
            TupleCopyableAnyCopyableAny::destroy(p as *mut TupleCopyableAnyCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAny).is_null() {
            TupleCopyableAny::destroy(p as *mut TupleCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>).is_null() {
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_3(
                p as *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeCopyableAny).is_null() {
            TupleElementOfImplCorpusTypeCopyableAny::destroy(p as *mut TupleElementOfImplCorpusTypeCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>).is_null() {
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_2(
                p as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            );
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
        if !(p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2).is_null() {
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::destroy(
                p as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_6(p: *mut rt::c_void) {
        if !(p as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>).is_null()
        {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_7(p: *mut rt::c_void) {
        if !(p as *mut tuple_13<ElementOfImplCorpusType, u8, bool>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_8(p: *mut rt::c_void) {
        if !(p as *mut tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_9(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny).is_null() {
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::destroy_copyable_any_tuple(
                p as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_10(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeU8).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_11(p: *mut rt::c_void) {
        if !(p as *mut tuple_1_4).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_ast_node_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<ASTNode, CopyableAny, CopyableAny>).is_null() {
            tuple::<ASTNode, CopyableAny, CopyableAny>::destroy_2(p as *mut tuple<ASTNode, CopyableAny, CopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple<i32, i32, tuple_1_3>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleI32I32U8Allocator).is_null() {
            TupleI32I32U8Allocator::destroy_3(p as *mut TupleI32I32U8Allocator);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleI32I32U8).is_null() {
            TupleI32I32U8::destroy_4(p as *mut TupleI32I32U8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut tuple_1_3).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_array_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleArray<array<i32, 4>>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_simd128_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleSimd128ArraySimd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>).is_null() {
            TupleList::<list<CopyableAny, allocator<CopyableAny>>>::destroy(
                p as *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_list_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleListList<list<i32, allocator<i32>>>).is_null() {
            TupleListList::<list<i32, allocator<i32>>>::destroy(p as *mut TupleListList<list<i32, allocator<i32>>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list_2(p: *mut rt::c_void) {
        if !(p as *mut TupleU8ListTupleU8).is_null() {
            TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(p as *mut TupleU8ListTupleU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>)
            .is_null()
        {
            TupleList::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::destroy(
                p as *mut TupleList<
                    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
                >,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_4(p: *mut rt::c_void) {
        if !(p as *mut TupleListList<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >)
            .is_null()
        {
            TupleListList::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>::destroy(p as *mut TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut TupleVariant).is_null() {
            TupleVariant::destroy(p as *mut TupleVariant);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_variant(p: *mut rt::c_void) {
        if !(p as *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >)
            .is_null()
        {
            TupleList::<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >::destroy_element_of_impl_corpus_type(
                p as *mut TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_list(p: *mut rt::c_void) {
        if !(p as *mut TupleU8ListU8).is_null() {
            TupleU8ListU8::destroy(p as *mut TupleU8ListU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_variant_list(p: *mut rt::c_void) {
        if !(p as *mut TupleList<list<VariantVariant, allocator<VariantVariant>>>).is_null() {
            TupleList::<list<VariantVariant, allocator<VariantVariant>>>::destroy(
                p as *mut TupleList<list<VariantVariant, allocator<VariantVariant>>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_set_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleI32Set).is_null() {
            TupleI32Set::destroy(p as *mut TupleI32Set);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleStringBasicStringCopyableAny).is_null() {
            TupleStringBasicStringCopyableAny::destroy(p as *mut TupleStringBasicStringCopyableAny);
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
        if !(p as *mut TupleStringBasicStringFlagsU8).is_null() {
            TupleStringBasicStringFlagsU8::destroy_6(p as *mut TupleStringBasicStringFlagsU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_4(p: *mut rt::c_void) {
        if !(p as *mut TupleStringBasicStringFlagsU16).is_null() {
            TupleStringBasicStringFlagsU16::destroy_6(p as *mut TupleStringBasicStringFlagsU16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_string_tuple_5(p: *mut rt::c_void) {
        if !(p as *mut TupleStringBasicStringI8).is_null() {
            TupleStringBasicStringI8::destroy(p as *mut TupleStringBasicStringI8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleCopyableAnyTupleCopyableAny).is_null() {
            TupleCopyableAnyTupleCopyableAny::destroy_copyable_any(p as *mut TupleCopyableAnyTupleCopyableAny);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_copyable_any_tuple_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut TupleTuple<TupleCopyableAny>).is_null() {
            TupleTuple::<TupleCopyableAny>::destroy(p as *mut TupleTuple<TupleCopyableAny>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleTuple<tuple_1_4>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleU8Tuple).is_null() {
            TupleU8Tuple::destroy(p as *mut TupleU8Tuple);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_9(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeTuple).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i8_tuple_variant(p: *mut rt::c_void) {
        if !(p as *mut TupleI8Variant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_tuple(p: *mut rt::c_void) {
        if !(p as *mut crate::lib::tuple::TupleElementOfImplCorpusTypeVariant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_2(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeVariant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_tuple_variant_list_2(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeVariantList).is_null() {
            TupleElementOfImplCorpusTypeVariantList::destroy_5(p as *mut TupleElementOfImplCorpusTypeVariantList);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_7(p: *mut rt::c_void) {
        if !(p as *mut TupleElementOfImplCorpusTypeVariantVariant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flag_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleFlagVariant).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_vector_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleI32VectorI32).is_null() {
            TupleI32VectorI32::destroy(p as *mut TupleI32VectorI32);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleModule).is_null() {
            TupleModule::destroy(p as *mut TupleModule);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleU8ElementOfImplCorpusType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u32_tuple(p: *mut rt::c_void) {
        if !(p as *mut tuple_1_5).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_graph_spec_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleModuleGraphSpec).is_null() {
            TupleModuleGraphSpec::destroy(p as *mut TupleModuleGraphSpec);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple(p: *mut rt::c_void) {
        if !(p as *mut TupleWasmOpcodeBoolSimd128).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_2(p: *mut rt::c_void) {
        if !(p as *mut tuple<WasmOpcode, Float32, Float32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_wasm_opcode_tuple_3(p: *mut rt::c_void) {
        if !(p as *mut TupleWasmOpcode).is_null() {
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
        if !(p as *mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>).is_null() {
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
        if !(p as *mut variant<TraitsString, CopyConstructorStringTuple>).is_null() {
            variant::<TraitsString, CopyConstructorStringTuple>::destroy(
                p as *mut variant<TraitsString, CopyConstructorStringTuple>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant(p: *mut rt::c_void) {
        if !(p as *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_2(p: *mut rt::c_void) {
        if !(p as *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_3(p: *mut rt::c_void) {
        if !(p as *mut VariantI8TupleU8).is_null() {
            VariantI8TupleU8::destroy(p as *mut VariantI8TupleU8);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_4(p: *mut rt::c_void) {
        if !(p as *mut VariantI8TupleU16).is_null() {
            VariantI8TupleU16::destroy(p as *mut VariantI8TupleU16);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_variant_5(p: *mut rt::c_void) {
        if !(p as *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant(p: *mut rt::c_void) {
        if !(p as *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_5(p: *mut rt::c_void) {
        if !(p as *mut VariantElementOfImplCorpusType).is_null() {
            VariantElementOfImplCorpusType::destroy(p as *mut VariantElementOfImplCorpusType);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_list(p: *mut rt::c_void) {
        if !(p as *mut VariantVariant).is_null() {
            VariantVariant::destroy(p as *mut VariantVariant);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_element_of_impl_corpus_type_tuple_variant_6(p: *mut rt::c_void) {
        if !(p as *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_flag_variant(p: *mut rt::c_void) {
        if !(p as *mut variant_2<__traits_2<Flag, Flag>, UnionFlag>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_generic_kind_variant(p: *mut rt::c_void) {
        if !(p as *mut variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_function_type_variant(p: *mut rt::c_void) {
        if !(p as *mut variant_3<8, CopyAssignmentArrayType>).is_null() {
            variant_3::<8, CopyAssignmentArrayType>::destroy(p as *mut variant_3<8, CopyAssignmentArrayType>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_num_type_variant(p: *mut rt::c_void) {
        if !(p as *mut VariantNumType).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_value_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<Value, allocator<Value>>).is_null() {
            vector::<Value, allocator<Value>>::destroy_value(p as *mut vector<Value, allocator<Value>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_regexp_dfa_edge(p: *mut rt::c_void) {
        if !(p as *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>).is_null() {
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::destroy(
                p as *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_i32_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<i32, allocator<i32>>).is_null() {
            vector::<i32, allocator<i32>>::destroy(p as *mut vector<i32, allocator<i32>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u8_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<u8, allocator<u8>>).is_null() {
            vector::<u8, allocator<u8>>::destroy(p as *mut vector<u8, allocator<u8>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_u16_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<u16, allocator<u16>>).is_null() {
            vector::<u16, allocator<u16>>::destroy(p as *mut vector<u16, allocator<u16>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_driver_action_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<DriverActionSpec, allocator<DriverActionSpec>>).is_null() {
            vector::<DriverActionSpec, allocator<DriverActionSpec>>::destroy(
                p as *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_edge_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<EdgeSpec, allocator<EdgeSpec>>).is_null() {
            vector::<EdgeSpec, allocator<EdgeSpec>>::destroy(p as *mut vector<EdgeSpec, allocator<EdgeSpec>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_source_module_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>).is_null() {
            vector::<SourceModuleSpec, allocator<SourceModuleSpec>>::destroy_2(
                p as *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_stmt_spec_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<StmtSpec, allocator<StmtSpec>>).is_null() {
            vector::<StmtSpec, allocator<StmtSpec>>::destroy(p as *mut vector<StmtSpec, allocator<StmtSpec>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_synthetic_module_kind_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>).is_null() {
            vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::destroy(
                p as *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_fuzz_binop_op_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>).is_null() {
            vector::<FuzzBinopOp, allocator<FuzzBinopOp>>::destroy(
                p as *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_field_type_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<FieldType, allocator<FieldType>>).is_null() {
            vector::<FieldType, allocator<FieldType>>::destroy(p as *mut vector<FieldType, allocator<FieldType>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_module_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<Module, allocator<Module>>).is_null() {
            vector::<Module, allocator<Module>>::destroy_2(p as *mut vector<Module, allocator<Module>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_recursion_group_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<RecursionGroup, allocator<RecursionGroup>>).is_null() {
            vector::<RecursionGroup, allocator<RecursionGroup>>::destroy_2(
                p as *mut vector<RecursionGroup, allocator<RecursionGroup>>,
            );
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_sub_type_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<SubType, allocator<SubType>>).is_null() {
            vector::<SubType, allocator<SubType>>::destroy_2(p as *mut vector<SubType, allocator<SubType>>);
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_val_type_vector(p: *mut rt::c_void) {
        if !(p as *mut vector<ValType, allocator<ValType>>).is_null() {
            vector::<ValType, allocator<ValType>>::destroy(p as *mut vector<ValType, allocator<ValType>>);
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
        if !(p as *mut Flags<i32, i32, i32>).is_null() {
            rt::operator_delete(p);
        }
    }

    #[inline]
    pub unsafe fn destroy_impl_shared_flag(p: *mut rt::c_void) {
        if !(p as *mut SharedFlag).is_null() {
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
        let p_2 = rt::operator_new(size_of::<list<CopyableAny, allocator<CopyableAny>>>())
            as *mut list<CopyableAny, allocator<CopyableAny>>;
        list::<CopyableAny, allocator<CopyableAny>>::construct_copy(
            p_2,
            p as *const list<CopyableAny, allocator<CopyableAny>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<list<ElementOfImplCorpusType, allocator<usize>>>())
            as *mut list<ElementOfImplCorpusType, allocator<usize>>;
        list::<ElementOfImplCorpusType, allocator<usize>>::construct_copy_2(
            p_2,
            p as *const list<ElementOfImplCorpusType, allocator<usize>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<list<i32, allocator<i32>>>()) as *mut list<i32, allocator<i32>>;
        list::<i32, allocator<i32>>::construct_copy_2(p_2, p as *const list<i32, allocator<i32>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 =
            rt::operator_new(size_of::<list<TupleI8, allocator<TupleI8>>>()) as *mut list<TupleI8, allocator<TupleI8>>;
        list::<TupleI8, allocator<TupleI8>>::construct_copy_2(p_2, p as *const list<TupleI8, allocator<TupleI8>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<ListElementOfImplCorpusType>()) as *mut ListElementOfImplCorpusType;
        ListElementOfImplCorpusType::construct_copy(p_2, p as *const ListElementOfImplCorpusType);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_list_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        >()) as *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>;
        list::<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>::construct_copy_2(
            p_2,
            p as *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<list<TupleU8ListU8, allocator<TupleU8ListU8>>>())
            as *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>;
        list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct_copy(
            p_2,
            p as *const list<TupleU8ListU8, allocator<TupleU8ListU8>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
        >())
            as *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>;
        list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::construct_copy(
            p_2,
            p as *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_list_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<list<TupleI8Variant, allocator<TupleI8Variant>>>())
            as *mut list<TupleI8Variant, allocator<TupleI8Variant>>;
        list::<TupleI8Variant, allocator<TupleI8Variant>>::construct_copy_2(
            p_2,
            p as *const list<TupleI8Variant, allocator<TupleI8Variant>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_3(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >())
            as *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>;
        list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::construct_copy(
            p_2,
            p as *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >())
            as *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>;
        list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct_copy(p_2, p as *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_8(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >())
            as *mut list<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >;
        list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::construct_copy(p_2, p as *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
        >()) as *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>;
        list::<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>::construct_copy_2(
            p_2,
            p as *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<list<VariantVariant, allocator<VariantVariant>>>())
            as *mut list<VariantVariant, allocator<VariantVariant>>;
        list::<VariantVariant, allocator<VariantVariant>>::construct_copy(
            p_2,
            p as *const list<VariantVariant, allocator<VariantVariant>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_basic_string(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<string>()) as *mut string, string::new_copy(p as *const string))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_bool_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<TupleBool>()) as *mut TupleBool, *(p as *mut TupleBool))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<TupleI8>()) as *mut TupleI8, *(p as *mut TupleI8)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_f64_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<TupleF64>()) as *mut TupleF64, *(p as *mut TupleF64)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>())
                as *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::new_copy(
                p as *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<CopyableAny, CopyableAny, CopyableAny>>())
                as *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
            tuple::<CopyableAny, CopyableAny, CopyableAny>::new_copy::<(), (), ()>(
                p as *const tuple<CopyableAny, CopyableAny, CopyableAny>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyCopyableAny>()) as *mut TupleCopyableAnyCopyableAny,
            TupleCopyableAnyCopyableAny::new_copy(p as *const TupleCopyableAnyCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAny>()) as *mut TupleCopyableAny,
            TupleCopyableAny::new_copy(p as *const TupleCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>())
                as *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::new_copy_element_of_impl_corpus_type(
                p as *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeCopyableAny>())
                as *mut TupleElementOfImplCorpusTypeCopyableAny,
            TupleElementOfImplCorpusTypeCopyableAny::new_copy(p as *const TupleElementOfImplCorpusTypeCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            >())
                as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::new_copy(
                p as *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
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
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>())
            as *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2;
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_copy(
            p_2,
            p as *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_6(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            >())
                as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            *(p as *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_7(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple_13<ElementOfImplCorpusType, u8, bool>>())
                as *mut tuple_13<ElementOfImplCorpusType, u8, bool>,
            *(p as *mut tuple_13<ElementOfImplCorpusType, u8, bool>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_8(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>())
                as *mut tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            *(p as *mut tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_9(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>())
                as *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::new_copy(
                p as *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_10(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeU8>()) as *mut TupleElementOfImplCorpusTypeU8,
            *(p as *mut TupleElementOfImplCorpusTypeU8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_11(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_1_4>()) as *mut tuple_1_4, *(p as *mut tuple_1_4))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_ast_node_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<tuple<ASTNode, CopyableAny, CopyableAny>>())
            as *mut tuple<ASTNode, CopyableAny, CopyableAny>;
        tuple::<ASTNode, CopyableAny, CopyableAny>::construct_copy_tuple(
            p_2,
            p as *const tuple<ASTNode, CopyableAny, CopyableAny>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<tuple<i32, i32, tuple_1_3>>()) as *mut tuple<i32, i32, tuple_1_3>,
            *(p as *mut tuple<i32, i32, tuple_1_3>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleI32I32U8Allocator>()) as *mut TupleI32I32U8Allocator,
            TupleI32I32U8Allocator::new_copy(p as *const TupleI32I32U8Allocator),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleI32I32U8>()) as *mut TupleI32I32U8,
            TupleI32I32U8::new_copy_i32(p as *const TupleI32I32U8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_tuple_4(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_1_3>()) as *mut tuple_1_3, *(p as *mut tuple_1_3))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_array_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleArray<array<i32, 4>>>()) as *mut TupleArray<array<i32, 4>>,
            *(p as *mut TupleArray<array<i32, 4>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleList<list<CopyableAny, allocator<CopyableAny>>>>())
            as *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>;
        TupleList::<list<CopyableAny, allocator<CopyableAny>>>::construct_copy(
            p_2,
            p as *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_list_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleListList<list<i32, allocator<i32>>>>())
            as *mut TupleListList<list<i32, allocator<i32>>>;
        TupleListList::<list<i32, allocator<i32>>>::construct_copy(
            p_2,
            p as *const TupleListList<list<i32, allocator<i32>>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleU8ListTupleU8>()) as *mut TupleU8ListTupleU8;
        TupleU8ListTupleU8::construct_copy(p_2, p as *const TupleU8ListTupleU8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        >())
            as *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>;
        TupleList::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::construct_copy(p_2, p as *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_4(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >())
            as *mut TupleListList<
                list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
            >;
        TupleListList::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>::construct_copy(p_2, p as *const TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleVariant>()) as *mut TupleVariant;
        TupleVariant::construct_copy(p_2, p as *const TupleVariant);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >())
            as *mut TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >;
        TupleList::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >::construct_copy(
            p_2,
            p as *const TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleU8ListU8>()) as *mut TupleU8ListU8;
        TupleU8ListU8::construct_copy(p_2, p as *const TupleU8ListU8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_variant_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleList<list<VariantVariant, allocator<VariantVariant>>>>())
            as *mut TupleList<list<VariantVariant, allocator<VariantVariant>>>;
        TupleList::<list<VariantVariant, allocator<VariantVariant>>>::construct_copy(
            p_2,
            p as *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleStringBasicStringCopyableAny>()) as *mut TupleStringBasicStringCopyableAny,
            TupleStringBasicStringCopyableAny::new_copy(p as *const TupleStringBasicStringCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleStringBasicStringString>()) as *mut TupleStringBasicStringString,
            TupleStringBasicStringString::new_copy(p as *const TupleStringBasicStringString),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_string_tuple_3(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleStringBasicStringI8>()) as *mut TupleStringBasicStringI8,
            TupleStringBasicStringI8::new_copy(p as *const TupleStringBasicStringI8),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleCopyableAnyTupleCopyableAny>()) as *mut TupleCopyableAnyTupleCopyableAny,
            TupleCopyableAnyTupleCopyableAny::new_copy(p as *const TupleCopyableAnyTupleCopyableAny),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_copyable_any_tuple_tuple_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleTuple<TupleCopyableAny>>()) as *mut TupleTuple<TupleCopyableAny>,
            TupleTuple::<TupleCopyableAny>::new_copy(p as *const TupleTuple<TupleCopyableAny>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleTuple<tuple_1_4>>()) as *mut TupleTuple<tuple_1_4>,
            *(p as *mut TupleTuple<tuple_1_4>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleU8Tuple>()) as *mut TupleU8Tuple;
        TupleU8Tuple::construct_copy(p_2, p as *const TupleU8Tuple);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_9(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeTuple>()) as *mut TupleElementOfImplCorpusTypeTuple,
            *(p as *mut TupleElementOfImplCorpusTypeTuple),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_tuple_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<TupleI8Variant>()) as *mut TupleI8Variant, *(p as *mut TupleI8Variant))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>())
                as *mut crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
            *(p as *mut crate::lib::tuple::TupleElementOfImplCorpusTypeVariant),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeVariant>())
                as *mut TupleElementOfImplCorpusTypeVariant,
            *(p as *mut TupleElementOfImplCorpusTypeVariant),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_tuple_variant_list_2(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<TupleElementOfImplCorpusTypeVariantList>())
            as *mut TupleElementOfImplCorpusTypeVariantList;
        TupleElementOfImplCorpusTypeVariantList::construct_copy_element_of_impl_corpus_type(
            p_2,
            p as *const TupleElementOfImplCorpusTypeVariantList,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_7(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleElementOfImplCorpusTypeVariantVariant>())
                as *mut TupleElementOfImplCorpusTypeVariantVariant,
            *(p as *mut TupleElementOfImplCorpusTypeVariantVariant),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_flag_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleFlagVariant>()) as *mut TupleFlagVariant,
            *(p as *mut TupleFlagVariant),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_vector_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleI32VectorI32>()) as *mut TupleI32VectorI32,
            TupleI32VectorI32::new_copy(p as *const TupleI32VectorI32),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<TupleU8ElementOfImplCorpusType>()) as *mut TupleU8ElementOfImplCorpusType,
            *(p as *mut TupleU8ElementOfImplCorpusType),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u32_tuple(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(rt::operator_new(size_of::<tuple_1_5>()) as *mut tuple_1_5, *(p as *mut tuple_1_5))
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i8_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>())
                as *mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
            *(p as *mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>),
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
        let p_2 = rt::operator_new(size_of::<variant<TraitsString, CopyConstructorStringTuple>>())
            as *mut variant<TraitsString, CopyConstructorStringTuple>;
        variant::<TraitsString, CopyConstructorStringTuple>::construct_copy(
            p_2,
            p as *const variant<TraitsString, CopyConstructorStringTuple>,
        );
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>())
                as *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            *(p as *mut variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_2(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<
                variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
            >())
                as *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
            *(p as *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_3(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantI8TupleU8>()) as *mut VariantI8TupleU8;
        VariantI8TupleU8::construct_copy(p_2, p as *const VariantI8TupleU8);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_4(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantI8TupleU16>()) as *mut VariantI8TupleU16;
        VariantI8TupleU16::construct_copy(p_2, p as *const VariantI8TupleU16);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_variant_5(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            >())
                as *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            *(p as *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_3<8, CopyAssignmentElementOfImplCorpusType>>())
                as *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            *(p as *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_5(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantElementOfImplCorpusType>()) as *mut VariantElementOfImplCorpusType;
        VariantElementOfImplCorpusType::construct_copy(p_2, p as *const VariantElementOfImplCorpusType);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_list(p: *mut rt::c_void) -> *mut rt::c_void {
        let p_2 = rt::operator_new(size_of::<VariantVariant>()) as *mut VariantVariant;
        VariantVariant::construct_copy(p_2, p as *const VariantVariant);
        p_2 as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_element_of_impl_corpus_type_tuple_variant_6(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>())
                as *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            *(p as *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_flag_variant(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<variant_2<__traits_2<Flag, Flag>, UnionFlag>>())
                as *mut variant_2<__traits_2<Flag, Flag>, UnionFlag>,
            *(p as *mut variant_2<__traits_2<Flag, Flag>, UnionFlag>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_regexp_dfa_edge(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>())
                as *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new_copy(
                p as *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
            ),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_i32_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<vector<i32, allocator<i32>>>()) as *mut vector<i32, allocator<i32>>,
            vector::<i32, allocator<i32>>::new_copy(p as *const vector<i32, allocator<i32>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u8_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<vector<u8, allocator<u8>>>()) as *mut vector<u8, allocator<u8>>,
            vector::<u8, allocator<u8>>::new_copy_vector(p as *const vector<u8, allocator<u8>>),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn copy_impl_u16_vector(p: *mut rt::c_void) -> *mut rt::c_void {
        rt::new_at(
            rt::operator_new(size_of::<vector<u16, allocator<u16>>>()) as *mut vector<u16, allocator<u16>>,
            vector::<u16, allocator<u16>>::new_copy(p as *const vector<u16, allocator<u16>>),
        ) as *mut rt::c_void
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

pub trait VTable: Sized {
    unsafe fn value() -> &'static rt::Const<AnyBaseVTable>;
}

rt::forward!(tuple<CopyableAny, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_COPYABLE_ANY_TUPLE_3);
rt::forward!(f64 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_F64);
rt::forward!(list<TupleI8, allocator<TupleI8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_LIST_TUPLE);
rt::forward!(variant_3<8, CopyAssignmentElementOfImplCorpusType> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT);
rt::forward!(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11);
rt::forward!(TupleElementOfImplCorpusTypeVariantVariant as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7);
rt::forward!(tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8);
rt::forward!(TupleI32VectorI32 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_VECTOR_TUPLE);
rt::forward!(TupleStringBasicStringString as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_2);
rt::forward!(u8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8);
rt::forward!(TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_TUPLE_VARIANT_VARIANT);
rt::forward!(tuple<i32, i32, tuple_1_3> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_2);
rt::forward!(variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I8_VARIANT);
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
rt::forward!(tuple_1_4 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE);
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
rt::forward!(variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2);
rt::forward!(TupleStringBasicStringCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_3);
rt::forward!(tuple_1_3 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE);
rt::forward!(TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_STRING_TUPLE_LIST);
rt::forward!(list<i32, allocator<i32>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_LIST);
rt::forward!(i32 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32);
rt::forward!(TupleTuple<tuple_1_4> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE);
rt::forward!(TupleU8ListU8 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_TUPLE_LIST);
rt::forward!(TupleElementOfImplCorpusTypeCopyableAny as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5);
rt::forward!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST);
rt::forward!(tuple_1_5 as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U32_TUPLE);
rt::forward!(variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6);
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
rt::forward!(variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT);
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
rt::forward!(variant_2<__traits_2<Flag, Flag>, UnionFlag> as VTable: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FLAG_VARIANT);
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
rt::forward!(variant_3<8, CopyAssignmentArrayType> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUNCTION_TYPE_VARIANT);
rt::forward!(u32 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U32_2);
rt::forward!(array<Simd128, 4> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_ARRAY_3);
rt::forward!(TupleSimd128ArraySimd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SIMD128_TUPLE);
rt::forward!(FuzzBinopOp as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_FUZZ_BINOP_OP);
rt::forward!(Module as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_MODULE);
rt::forward!(tuple_1_3 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_5);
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
rt::forward!(variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_GENERIC_KIND_VARIANT);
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
rt::forward!(SetI32Allocator as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_SET);
rt::forward!(array<i32, 4> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_ARRAY_2);
rt::forward!(TupleWasmOpcodeWasmOpcodeSimd128 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_WASM_OPCODE_TUPLE_4);
rt::forward!(vector<SubType, allocator<SubType>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_SUB_TYPE_VECTOR);
rt::forward!(TupleI32I32U8 as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_I32_TUPLE_6);
rt::forward!(vector<u8, allocator<u8>> as VTable_2: value() -> &'static rt::Const<AnyBaseVTable> = &V_TABLE_U8_VECTOR_2);

pub trait TypeId: Sized {
    unsafe fn value() -> &'static rt::Const<*const rt::c_void>;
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
                false_type { _empty: 0, _of: std::marker::PhantomData },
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
        T: VTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_2<T: Copy, U: Copy>(p1: in_place_type_t<T>, args: U) -> Self
    where
        T: VTable_2 + ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p = rt::operator_new(size_of::<T>()) as *mut T;
                    <T as ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(p, args);
                    p
                },
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_move_2<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: VTable_2,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_move<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: VTable_2 + NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t_false_type::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()) as *mut T,
                    <T as NewWithZone<*mut T, (), false, (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_string(
        p1: in_place_type_t<pair<string, Value>>,
        args: *mut pair<string, Value>,
    ) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type::<pair<string, Value>>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                {
                    let p = rt::operator_new(size_of::<pair<string, Value>>()) as *mut pair<string, Value>;
                    pair::<string, Value>::construct_move_string(p, args);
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
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<Flag>()) as *mut Flag, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_generic_kind(p1: in_place_type_t<u32>, args: GenericKind) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_generic_kind(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<GenericKind>()) as *mut GenericKind, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_type_t_wasm_opcode(p1: in_place_type_t<u32>, args: WasmOpcode) -> Self {
        Self {
            base: AnyBase::with_in_place_t_false_type_wasm_opcode(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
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

rt::forward!(MoveOnlyAny as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyableAny {
    pub base: AnyBase,
}

impl CopyableAny {
    #[inline]
    pub unsafe fn new<T: Copy>(p1: in_place_type_t<T>, args: T) -> Self
    where
        T: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_3<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: VTable + NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(
                    rt::operator_new(size_of::<T>()) as *mut T,
                    <T as NewWithZone<*mut T, (), false, (), (), false>>::new(args),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: VTable + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(IN_PLACE, false_type { _empty: 0, _of: std::marker::PhantomData }, {
                let p = rt::operator_new(size_of::<T>()) as *mut T;
                <T as ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(p, args);
                p
            }),
        }
    }

    #[inline]
    pub unsafe fn new_4<T: Copy>(p1: in_place_type_t<T>, args: *mut T) -> Self
    where
        T: VTable,
    {
        Self {
            base: AnyBase::with_in_place_t::<T>(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
                rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, *args),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_flag(p1: in_place_type_t<i32>, args: Flag) -> Self {
        Self {
            base: AnyBase::with_in_place_t_flag(
                IN_PLACE,
                false_type { _empty: 0, _of: std::marker::PhantomData },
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

rt::forward!(CopyableAny as NewWithZone<*const CopyableAny, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(CopyableAny as NewWithZone<*mut CopyableAny, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CopyableAny as AssignMove<*const CopyableAny, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(CopyableAny as AssignMove<*mut CopyableAny, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(CopyableAny as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

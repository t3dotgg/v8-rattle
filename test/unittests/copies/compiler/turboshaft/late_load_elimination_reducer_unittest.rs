// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::assembler::{AssemblerData, AssemblerOpInterfaceVariableReducer};
use crate::src::compiler::turboshaft::builtin_call_descriptors::FindOrderedHashEntryArguments;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StructSetOpKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, memory_representation_enum,
};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::wasm::value_type::{ModuleTypeIndex, RefTypeKind, TypeIndex, ValueType};
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::{
    LateLoadEliminationReducerTest,
    LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2,
    LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure, WasmLoadEliminationReducerTest,
    WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::reducer_test::{CaptureHelper, TestInstance};
use rt::{Place as _, Ptr, Text as _};

impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn load_from_object(
        &self,
        asm: Ptr<TestInstance>,
        object: V<HeapObject>,
        offset: V<Word64>,
        memory_rep: MemoryRepresentation,
    ) -> V<Word32> {
        V::from_op_index(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).load_optional_op_index(
                object.base,
                OptionalOpIndex::from_op_index(offset.base),
                LoadOpKind::tagged_base(),
                memory_rep,
                HEAP_OBJECT_TAG,
                0,
            ),
        )
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let result: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional(
                    ConstOrV::from_v(truncate),
                    asm.get_parameter::<Object>(0),
                    asm.get_parameter::<Object>(1),
                    BranchHint::None,
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(result.base);
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional(ConstOrV::from_v(truncate), asm.get_parameter::<Object>(0), load, BranchHint::None)
                .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let other_load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let result: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional(ConstOrV::from_v(truncate), asm.get_parameter::<Object>(0), other_load, BranchHint::None)
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(result.base);
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let other_load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let other_temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(other_load);
        let other_truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(other_temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"other_truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let result: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional_word_with_bits(
                    ConstOrV::from_v(truncate),
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(42),
                    other_truncate,
                    BranchHint::None,
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .tag_smi(ConstOrV::from_v(result))
                .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let other_load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let result: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional(ConstOrV::from_v(truncate), asm.get_parameter::<Object>(0), other_load, BranchHint::None)
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(result.base);
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let other_load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"other_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let other_temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(other_load);
        let other_truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(other_temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"other_truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let result: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional_word_with_bits(
                    ConstOrV::from_v(truncate),
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(42),
                    other_truncate,
                    BranchHint::None,
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .tag_smi(ConstOrV::from_v(result))
                .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let load: V<Object> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    asm.get_parameter::<Object>(0).base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    RegisterRepresentation::tagged(),
                    0,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Object>::from_op_index(t_2.assign(a))
        };
        let temp = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(load);
        let truncate: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .truncate_word_ptr_to_word32(ConstOrV::from_v(temp))
                .base;
            rt::scoped!(string, t = string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        let result: V<Word64> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .conditional_word_with_bits(
                    ConstOrV::from_v(truncate),
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(0)),
                    temp,
                    BranchHint::None,
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"result".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word64>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_word_ptr_to_smi_3(result)
                .base,
        );
    }
}

impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let obj1 = V::<HeapObject>::cast(asm.get_parameter::<Object>(0));
        let obj2 = V::<HeapObject>::cast(asm.get_parameter::<Object>(1));
        let index = asm.get_parameter::<Word64>(2);
        // Initial load from obj2 at offset 8.
        let offset: i32 = 8;
        let rep = MemoryRepresentation { value: memory_representation_enum::INT32 };
        let load0: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    obj2.base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    rep,
                    RegisterRepresentation::word32(),
                    offset,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load0".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        // Indexed store to obj1 (which may alias obj2).
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_optional_op_index(
            obj1.base,
            OptionalOpIndex::from_op_index(index.base),
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .word32_constant_i32(42)
                .base,
            LoadOpKind::tagged_base(),
            rep,
            WriteBarrierKind::NoWriteBarrier,
            /* offset= */ 0,
            2,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        // Second load from obj2 at offset 8.
        let load1: V<Word32> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    obj2.base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base(),
                    rep,
                    RegisterRepresentation::word32(),
                    offset,
                    0,
                );
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector_op_index(),
        );
    }
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let table = asm.get_parameter::<Object>(0);
        let key = V::<Smi>::cast(asm.get_parameter::<Object>(1));
        let map_op: V<Smi> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .find_ordered_hash_map_entry(table, key)
                .base;
            rt::scoped!(string, t = string::with_value(c"map_op".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Smi>::from_op_index(t_2.assign(a))
        };
        let set_op: V<Smi> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .find_ordered_hash_set_entry(table, key)
                .base;
            rt::scoped!(string, t = string::with_value(c"set_op".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Smi>::from_op_index(t_2.assign(a))
        };
        let int32_op: V<Word64> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .find_ordered_hash_map_entry_for_int32_key(
                    table,
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(0),
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"int32_op".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word64>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[map_op.base, set_op.base, int32_op.base])),
        );
    }
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let table = asm.get_parameter::<Object>(0);
        let first0 = V::<String>::cast(asm.get_parameter::<Object>(1));
        let first1 = V::<String>::cast(asm.get_parameter::<Object>(2));
        let mut escaped_alloc = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .allocate::<ConsString>(
            ConstOrV::from_v(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word_ptr_constant(size_of::<ConsString>()),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).initialize_field_field_access(
            escaped_alloc.p(),
            Ptr::to(&mut AccessBuilder::for_cons_string_first()),
            V::from_v_string(first0),
        );
        let escaped_str = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .finish_initialization(escaped_alloc.p());
        let mut local_alloc = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .allocate::<ConsString>(
                ConstOrV::from_v(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word_ptr_constant(size_of::<ConsString>()),
                ),
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).initialize_field_field_access(
            local_alloc.p(),
            Ptr::to(&mut AccessBuilder::for_cons_string_first()),
            V::from_v_string(first1),
        );
        let local_str = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .finish_initialization(local_alloc.p());
        let entry = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .call_builtin_context(
                asm.context(),
                Ptr::to(&mut FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> {
                    table,
                    key: V::<Object>::from_v_cons_string(escaped_str),
                }),
            );
        // String::make_thin overwrites ConsString::first with ThinString::actual.
        let escaped_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_field::<String>(V::from_v_cons_string(escaped_str), {
                    t = AccessBuilder::for_thin_string_actual();
                    t.p()
                })
                .base;
            rt::scoped!(string, t_3 = string::with_value(c"escaped_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t_3.p()));
            V::<String>::from_op_index(t_2.assign(a))
        };
        let local_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_field::<String>(V::from_v_cons_string(local_str), {
                    t = AccessBuilder::for_cons_string_first();
                    t.p()
                })
                .base;
            rt::scoped!(string, t_2 = string::with_value(c"local_load".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_3 = asm.capture_helper_for_macro(t_2.p()));
            V::<String>::from_op_index(t_3.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[entry.base, escaped_load.base, local_load.base])),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_optional_op_index_register_representation(
                        asm.get_parameter::<Object>(0).base,
                        OptionalOpIndex::new(),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::int32(),
                        RegisterRepresentation::word32(),
                        4,
                        0,
                    ),
            )
        };
        let load0: V<Word32> = make_load();
        let load1: V<Word32> = {
            let a = make_load().base;
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        // Make sure to keep both loads alive.
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector_op_index(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_optional_op_index_register_representation(
                        asm.get_parameter::<Object>(0).base,
                        OptionalOpIndex::new(),
                        LoadOpKind::tagged_base().atomic(),
                        MemoryRepresentation::int32(),
                        RegisterRepresentation::word32(),
                        4,
                        0,
                    ),
            )
        };
        let load0: V<Word32> = make_load();
        let load1: V<Word32> = {
            let a = make_load().base;
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector_op_index(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_optional_op_index_register_representation(
                        asm.get_parameter::<Object>(0).base,
                        OptionalOpIndex::new(),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::int32(),
                        RegisterRepresentation::word32(),
                        4,
                        0,
                    ),
            )
        };
        let load0: V<Word32> = make_load();
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .finish_initialization(Ptr::to(
                &mut rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .allocate::<HeapObject>(
                        ConstOrV::from_v(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .word_ptr_constant(16),
                        ),
                        AllocationType::SharedOld,
                        AllocationAlignment::TaggedAligned,
                    ),
            ));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_optional_op_index(
            fresh.base,
            OptionalOpIndex::new(),
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let load1: V<Word32> = {
            let a = make_load().base;
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector_op_index(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_optional_op_index_register_representation(
                        asm.get_parameter::<Object>(0).base,
                        OptionalOpIndex::new(),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::int32(),
                        RegisterRepresentation::word32(),
                        4,
                        0,
                    ),
            )
        };
        let load0: V<Word32> = make_load();
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .finish_initialization(Ptr::to(
                &mut rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .allocate::<HeapObject>(
                        ConstOrV::from_v(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .word_ptr_constant(16),
                        ),
                        AllocationType::SharedOld,
                        AllocationAlignment::TaggedAligned,
                    ),
            ));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .store_optional_op_index_atomic_memory_order(
                fresh.base,
                OptionalOpIndex::new(),
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
                LoadOpKind::tagged_base().atomic(),
                MemoryRepresentation::int32(),
                WriteBarrierKind::NoWriteBarrier,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
                8,
                0,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        let load1: V<Word32> = {
            let a = make_load().base;
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector_op_index(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_optional_op_index_register_representation(
                        asm.get_parameter::<Object>(0).base,
                        OptionalOpIndex::new(),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::int32(),
                        RegisterRepresentation::word32(),
                        4,
                        0,
                    ),
            )
        };
        let load0: V<Word32> = make_load();
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .finish_initialization(Ptr::to(
                &mut rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .allocate::<HeapObject>(
                        ConstOrV::from_v(
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .word_ptr_constant(16),
                        ),
                        AllocationType::SharedOld,
                        AllocationAlignment::TaggedAligned,
                    ),
            ));
        let intervening = V::<Word32>::from_op_index(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .load_optional_op_index_register_representation(
                    fresh.base,
                    OptionalOpIndex::new(),
                    LoadOpKind::tagged_base().atomic(),
                    MemoryRepresentation::int32(),
                    RegisterRepresentation::word32(),
                    8,
                    0,
                ),
        );
        let load1: V<Word32> = {
            let a = make_load().base;
            rt::scoped!(string, t = string::with_value(c"load1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Word32>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[load0, intervening, load1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new());
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new()).base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(
            asm,
            self.struct_type,
            optional_2::from_value(atomic_memory_order::SEQ_CST),
        );
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(
                asm,
                self.struct_type,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
            )
            .base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new());
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional_2::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new()).base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new());
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            1,
            CheckForNull::WithNullCheck,
            optional_2::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new()).base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new());
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new()).base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.sub_type,
                ModuleTypeIndex { base: TypeIndex { index: 1 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(10),
            ),
            self.sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(20),
            ),
            self.super_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .struct_get(
                    V::from_v_wasm_struct(fresh),
                    self.sub_type,
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    0,
                    true,
                    CheckForNull::WithoutNullCheck,
                    optional_2::new(),
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"get".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(10),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(20),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .struct_get(
                    V::from_v_wasm_struct(fresh),
                    self.struct_type,
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    0,
                    true,
                    CheckForNull::WithoutNullCheck,
                    optional_2::new(),
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"get".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(10),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let nullable_struct_ref = ValueType::ref_null_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::new(false),
            RefTypeKind::Struct,
        );
        let struct_ref = ValueType::ref_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::new(false),
            RefTypeKind::Struct,
        );
        let non_null = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).assert_not_null(
            V::from_v_wasm_struct(fresh),
            nullable_struct_ref,
            trap_id::TRAP_NULL_DEREFERENCE,
        );
        let annotated = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .annotate_wasm_type(non_null, struct_ref);
        let casted = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).wasm_type_cast(
            annotated,
            OptionalV::from_v(V::<Map>::cast(asm.get_parameter::<Object>(0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).global_set(
            V::cast(asm.get_parameter::<Object>(0)),
            V::from_v_object(casted),
            self.global,
        );
        // A struct_set on an arbitrary struct can now alias `fresh`.
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::cast(asm.get_parameter::<Object>(0)),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(20),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .struct_get(
                    V::from_v_wasm_struct(fresh),
                    self.struct_type,
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    0,
                    true,
                    CheckForNull::WithoutNullCheck,
                    optional_2::new(),
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"get".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let nullable_struct_ref = ValueType::ref_null_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::new(false),
            RefTypeKind::Struct,
        );
        let struct_ref = ValueType::ref_module_type_index(
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            SharedFlag::new(false),
            RefTypeKind::Struct,
        );
        let fresh = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_allocate_struct(
                V::cast(asm.get_parameter::<Object>(0)),
                self.struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::from_v_wasm_struct(fresh),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(10),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let is_null = (*rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer))
            .is_null(V::from_v_wasm_struct(fresh), nullable_struct_ref);
        let type_check = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .wasm_type_check(
                V::from_v_wasm_struct(fresh),
                OptionalV::from_v(V::<Map>::cast(asm.get_parameter::<Object>(0))),
                WasmTypeCheckConfig {
                    from: nullable_struct_ref,
                    to: struct_ref,
                    exactness: SubtypeCheckExactness::MayBeSubtype,
                },
            );
        let annotated = V::<Object>::from_v_wasm_struct(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .annotate_wasm_type(fresh, struct_ref),
        );
        let casted = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).wasm_type_cast(
            annotated,
            OptionalV::from_v(V::<Map>::cast(asm.get_parameter::<Object>(0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        // A struct_set on another struct must not invalidate `fresh` because
        // `is_null`, `wasm_type_check`, `WasmTypeAnnotation`, and `wasm_type_cast`
        // do not create escaping aliases.
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).struct_set(
            V::cast(asm.get_parameter::<Object>(0)),
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(20),
            ),
            self.struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional_2::new(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .struct_get(
                    V::cast(casted),
                    self.struct_type,
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    0,
                    true,
                    CheckForNull::WithoutNullCheck,
                    optional_2::new(),
                )
                .base;
            rt::scoped!(string, t = string::with_value(c"get".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[
                V::<Any>::from_v_word32_word_with_bits(is_null),
                V::<Any>::from_v_word32_word_with_bits(type_check),
                get,
            ]))
            .to_vector_op_index(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new());
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .store_optional_op_index_atomic_memory_order(
                asm.get_parameter::<Word64>(1).base,
                OptionalOpIndex::new(),
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
                LoadOpKind::raw_aligned().atomic(),
                MemoryRepresentation::int32(),
                WriteBarrierKind::NoWriteBarrier,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
                8,
                0,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        let get1: V<Any> = {
            let a = WasmLoadEliminationReducerTest::make_struct_get(asm, self.struct_type, optional_2::new()).base;
            rt::scoped!(string, t = string::with_value(c"get1".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(CaptureHelper, t_2 = asm.capture_helper_for_macro(t.p()));
            V::<Any>::from_op_index(t_2.assign(a))
        };
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(0),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector_op_index(),
        );
    }
}

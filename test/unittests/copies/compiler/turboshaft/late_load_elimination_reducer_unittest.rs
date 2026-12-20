// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/late-load-elimination-reducer-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::assembler::{AssemblerData, AssemblerOpInterfaceVariableReducer};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    CAN_TRIGGER_LAZY_DEOPT, FindOrderedHashEntry, FindOrderedHashEntryArguments,
};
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

impl LateLoadEliminationReducerTest {
    #[inline]
    pub unsafe fn load_from_object(
        this: *mut Self,
        asm: *mut TestInstance,
        object: V<HeapObject>,
        offset: V<Word64>,
        memory_rep: MemoryRepresentation,
    ) -> V<Word32> {
        V::from_op_index(AssemblerOpInterfaceVariableReducer::load_optional_op_index_op_index_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            object.base,
            OptionalOpIndex::from_op_index(offset.base),
            LoadOpKind::tagged_base(),
            memory_rep,
            HEAP_OBJECT_TAG,
            0,
        ))
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_object(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                TestInstance::get_parameter::<Object>(asm, 1),
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::conditional_object(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                load,
                BranchHint::None,
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_object(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                other_load,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            other_load,
        );
        let other_truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(other_temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    42,
                ),
                other_truncate,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::tag_smi_assembler_op_interface(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(result),
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let other_load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_object(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                TestInstance::get_parameter::<Object>(asm, 0),
                other_load,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            result.base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let other_load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let other_temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            other_load,
        );
        let other_truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(other_temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"other_truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    42,
                ),
                other_truncate,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::tag_smi_assembler_op_interface(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(result),
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let load: V<Object> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                TestInstance::get_parameter::<Object>(asm, 0).base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                RegisterRepresentation::tagged(),
                0,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Object>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let temp = AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            load,
        );
        let truncate: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(temp),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let result: V<Word64> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::conditional_word64(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_v(truncate),
                AssemblerOpInterfaceVariableReducer::bitcast_tagged_to_word_ptr_2(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0),
                ),
                temp,
                BranchHint::None,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word64>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::bitcast_word_ptr_to_smi_4(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                result,
            )
            .base,
        );
    }
}

impl LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let obj1 = V::<HeapObject>::cast(TestInstance::get_parameter::<Object>(asm, 0));
        let obj2 = V::<HeapObject>::cast(TestInstance::get_parameter::<Object>(asm, 1));
        let index = TestInstance::get_parameter::<Word64>(asm, 2);
        // Initial load from obj2 at offset 8.
        let offset: i32 = 8;
        let rep = MemoryRepresentation { value: memory_representation_enum::INT32 };
        let load0: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                obj2.base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                rep,
                RegisterRepresentation::word32(),
                offset,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load0".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        // Indexed store to obj1 (which may alias obj2).
        AssemblerOpInterfaceVariableReducer::store_optional_op_index_op_index_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            obj1.base,
            OptionalOpIndex::from_op_index(index.base),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                42,
            )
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
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                obj2.base,
                OptionalOpIndex::new(),
                LoadOpKind::tagged_base(),
                rep,
                RegisterRepresentation::word32(),
                offset,
                0,
            );
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector(),
        );
    }
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let table = TestInstance::get_parameter::<Object>(asm, 0);
        let key = V::<Smi>::cast(TestInstance::get_parameter::<Object>(asm, 1));
        let map_op: V<Smi> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::find_ordered_hash_map_entry(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                table,
                key,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"map_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Smi>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let set_op: V<Smi> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::find_ordered_hash_set_entry(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                table,
                key,
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"set_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Smi>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let int32_op: V<Word64> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::find_ordered_hash_map_entry_for_int32_key(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                table,
                AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    0,
                ),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"int32_op".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word64>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[map_op.base, set_op.base, int32_op.base])),
        );
    }
}

impl LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let table = TestInstance::get_parameter::<Object>(asm, 0);
        let first0 = V::<String>::cast(TestInstance::get_parameter::<Object>(asm, 1));
        let first1 = V::<String>::cast(TestInstance::get_parameter::<Object>(asm, 2));
        let mut escaped_alloc = AssemblerOpInterfaceVariableReducer::allocate_2::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceVariableReducer::word_ptr_constant::<
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                size_of::<ConsString>(),
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceVariableReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &raw mut escaped_alloc,
            &AccessBuilder::for_cons_string_first(),
            V::from_v(first0),
        );
        let escaped_str = AssemblerOpInterfaceVariableReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &raw mut escaped_alloc,
        );
        let mut local_alloc = AssemblerOpInterfaceVariableReducer::allocate_2::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceVariableReducer::word_ptr_constant::<
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                size_of::<ConsString>(),
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceVariableReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &raw mut local_alloc,
            &AccessBuilder::for_cons_string_first(),
            V::from_v(first1),
        );
        let local_str = AssemblerOpInterfaceVariableReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &raw mut local_alloc,
        );
        let entry = AssemblerOpInterfaceVariableReducer::call_builtin_context::<
            FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }>,
            _,
            Smi,
            { FindOrderedHashEntry::<{ builtin::FindOrderedHashMapEntry }>::FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY },
            { CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            TestInstance::context(asm),
            &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> {
                table,
                key: V::<Object>::from_v(escaped_str),
            },
        );
        // String::MakeThin overwrites ConsString::first with ThinString::actual.
        let escaped_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_field::<String, (), (), (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::from_v(escaped_str),
                {
                    t = AccessBuilder::for_thin_string_actual();
                    &raw const t
                },
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t_3.p() = string::with_value(c"escaped_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
            V::<String>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        let local_load: V<String> = {
            let mut t = rt::room!(FieldAccess);
            rt::temp!(t_2, string);
            rt::temp!(t_3, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::load_field::<String, (), (), (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::from_v(local_str),
                {
                    t = AccessBuilder::for_cons_string_first();
                    &raw const t
                },
            )
            .base;
            TestInstance::capture_helper_for_macro(t_3.p(), asm, {
                *t_2.p() = string::with_value(c"local_load".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            V::<String>::from_op_index(CaptureHelper::assign(t_3.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[entry.base, escaped_load.base, local_load.base])),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0).base,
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
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = make_load().base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        // Make sure to keep both loads alive.
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0).base,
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
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = make_load().base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0).base,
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
        let fresh = AssemblerOpInterfaceVariableReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &mut AssemblerOpInterfaceVariableReducer::allocate_2::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceVariableReducer::word_ptr_constant::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), 16
                )),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        AssemblerOpInterfaceVariableReducer::store_optional_op_index_op_index_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )
            .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let load1: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = make_load().base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0).base,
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
        let fresh = AssemblerOpInterfaceVariableReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &mut AssemblerOpInterfaceVariableReducer::allocate_2::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceVariableReducer::word_ptr_constant::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), 16
                )),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        AssemblerOpInterfaceVariableReducer::store_optional_op_index_atomic_memory_order_op_index(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            fresh.base,
            OptionalOpIndex::new(),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )
            .base,
            LoadOpKind::tagged_base().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::from_value(atomic_memory_order::SEQ_CST),
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let load1: V<Word32> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = make_load().base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, load1])).to_vector(),
        );
    }
}

impl WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let make_load = move || {
            V::<Word32>::from_op_index(
                AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    TestInstance::get_parameter::<Object>(asm, 0).base,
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
        let fresh = AssemblerOpInterfaceVariableReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            &mut AssemblerOpInterfaceVariableReducer::allocate_2::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceVariableReducer::word_ptr_constant::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), 16
                )),
                AllocationType::SharedOld,
                AllocationAlignment::TaggedAligned,
            ),
        );
        let intervening = V::<Word32>::from_op_index(
            AssemblerOpInterfaceVariableReducer::load_optional_op_index_register_representation(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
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
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = make_load().base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"load1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Word32>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[load0, intervening, load1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(
            asm,
            (*this).struct_type,
            optional::from_value(atomic_memory_order::SEQ_CST),
        );
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = WasmLoadEliminationReducerTest::make_struct_get(
                asm,
                (*this).struct_type,
                optional::from_value(atomic_memory_order::SEQ_CST),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            1,
            CheckForNull::WithNullCheck,
            optional::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                10,
            )),
            (*this).sub_type,
            ModuleTypeIndex { base: TypeIndex { index: 1 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                20,
            )),
            (*this).super_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::struct_get(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::from_v(fresh),
                (*this).sub_type,
                ModuleTypeIndex { base: TypeIndex { index: 1 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::from_value(atomic_memory_order::SEQ_CST),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::struct_get(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::from_v(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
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
        let non_null = AssemblerOpInterfaceVariableReducer::assert_not_null(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            nullable_struct_ref,
            trap_id::TRAP_NULL_DEREFERENCE,
        );
        let annotated = AssemblerOpInterfaceVariableReducer::annotate_wasm_type_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            non_null,
            struct_ref,
        );
        let casted = AssemblerOpInterfaceVariableReducer::wasm_type_cast(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            annotated,
            OptionalV::from_v(V::<Map>::cast(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        AssemblerOpInterfaceVariableReducer::global_set_assembler(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            V::from_v(casted),
            (*this).global,
        );
        // A struct_set on an arbitrary struct can now alias `fresh`.
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::struct_get(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::from_v(fresh),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get])).to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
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
        let fresh = AssemblerOpInterfaceVariableReducer::wasm_allocate_struct(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
        );
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                10,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithoutNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Initialize,
        );
        let is_null = AssemblerOpInterfaceVariableReducer::is_null(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            nullable_struct_ref,
        );
        let type_check = AssemblerOpInterfaceVariableReducer::wasm_type_check(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::from_v(fresh),
            OptionalV::from_v(V::<Map>::cast(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        let annotated = V::<Object>::from_v(AssemblerOpInterfaceVariableReducer::annotate_wasm_type_2(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            fresh,
            struct_ref,
        ));
        let casted = AssemblerOpInterfaceVariableReducer::wasm_type_cast(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            annotated,
            OptionalV::from_v(V::<Map>::cast(TestInstance::get_parameter::<Object>(asm, 0))),
            WasmTypeCheckConfig {
                from: nullable_struct_ref,
                to: struct_ref,
                exactness: SubtypeCheckExactness::MayBeSubtype,
            },
        );
        // A struct_set on another struct must not invalidate `fresh` because
        // `IsNull`, `wasm_type_check`, `WasmTypeAnnotation`, and `wasm_type_cast`
        // do not create escaping aliases.
        AssemblerOpInterfaceVariableReducer::struct_set(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::cast(TestInstance::get_parameter::<Object>(asm, 0)),
            V::from_v(AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                20,
            )),
            (*this).struct_type,
            ModuleTypeIndex { base: TypeIndex { index: 0 } },
            0,
            CheckForNull::WithNullCheck,
            optional::<u8>::new_2(),
            WriteBarrierKind::NoWriteBarrier,
            StructSetOpKind::Assign,
        );
        let get: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a = AssemblerOpInterfaceVariableReducer::struct_get(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                V::cast(casted),
                (*this).struct_type,
                ModuleTypeIndex { base: TypeIndex { index: 0 } },
                0,
                true,
                CheckForNull::WithoutNullCheck,
                optional::<u8>::new_2(),
            )
            .base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[
                V::<Any>::from_v(is_null),
                V::<Any>::from_v(type_check),
                get,
            ]))
            .to_vector(),
        );
    }
}

impl WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let get0 = WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2());
        AssemblerOpInterfaceVariableReducer::store_optional_op_index_atomic_memory_order_op_index(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            TestInstance::get_parameter::<Word64>(asm, 1).base,
            OptionalOpIndex::new(),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            )
            .base,
            LoadOpKind::raw_aligned().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::from_value(atomic_memory_order::SEQ_CST),
            8,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let get1: V<Any> = {
            rt::temp!(t, string);
            rt::temp!(t_2, CaptureHelper);
            let a =
                WasmLoadEliminationReducerTest::make_struct_get(asm, (*this).struct_type, optional::<u8>::new_2()).base;
            TestInstance::capture_helper_for_macro(t_2.p(), asm, {
                *t.p() = string::with_value(c"get1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            V::<Any>::from_op_index(CaptureHelper::assign(t_2.live(), a))
        };
        AssemblerOpInterfaceVariableReducer::return_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32_emit_projection_reducer(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                0,
            ),
            vector_of_initializer_list(initializer_list::of(&[get0, get1])).to_vector(),
        );
    }
}

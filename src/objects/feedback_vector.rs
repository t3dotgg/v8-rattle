// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/feedback-vector-inl.h, src/objects/feedback-vector.cc, src/objects/feedback-vector.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, __atomic_base_u8_0, atomic_i32, atomic_u8};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::bit_field::{
    BitField_CallFeedbackContent_2_1, BitField_SpeculationMode_0_2, BitField_bool_17_1, BitField_bool_18_1,
    BitField_bool_30_1, BitField_u32_0_12, BitField_u32_12_18, BitField_u32_3_29, BitField_u32_6_11,
    BitSetComputer_FeedbackSlotKind_5_32_u32, base_BitField_Kind_0_4_7db43,
};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::memory::{ReadUnalignedValue_i32, WriteUnalignedValue_i32};
use crate::src::base::platform::mutex::{MutexGuard, MutexGuardIf};
use crate::src::base::small_vector::SmallVector_HeapObjectReferenceType_4;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{VectorOf_MapHandles_ref, Vector_DirectHandle_Map};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, CallFeedbackContent, ForInFeedback, GeneralizeKeyedAccessLoadMode,
    IcCheckType, InlineCacheState, KeyedAccessLoadMode, KeyedAccessStoreMode, LanguageMode, RelaxedLoadTag,
    RelaxedStoreTag, SpeculationMode, StoreModeIsInBounds, TypeOfFeedback, TypeOfFeedback_Result_, TypeofMode,
    allocation_type, for_in_feedback, heap_object_reference_type, ic_check_type, inline_cache_state, is_strict,
    kAcquireLoad, kDontAdapt, kInt32Size, kMaxInt, kObjectAlignmentMask, kRelaxedLoad, kRelaxedStore, kReleaseStore,
    kTaggedSize, kUInt16Size, keyed_access_load_mode, keyed_access_store_mode, language_mode, speculation_mode,
    typeof_mode,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda;
use crate::src::copies::base::bits::CountPopulation_u32;
use crate::src::copies::base::logging::{
    CmpEQImpl_6299, CmpEQImpl_CodeKind_CodeKind, CmpEQImpl_i32_u32, CmpGEImpl_i32_i32, CmpGTImpl_u32_i32,
    CmpLTImpl_u32_u32, base_CmpEQImpl_State_State_State_State_424_75f30,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_c0c0a;
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_da23, optional_209d, optional_DisallowGarbageCollection, optional_Tagged_Code,
};
use crate::src::copies::lib::__utility::pair::{
    get_0_55cd, get_1_54c7, make_pair_5506, make_pair_8b0c, make_pair_ccec, pair_2964, pair_DirectHandle_Map_aa6b,
};
use crate::src::copies::lib::tuple::{tie_a2c3, tuple_971a};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandleSmallVector_Object_4, DirectHandleVector_FeedbackCell, DirectHandle_ArrayList,
    DirectHandle_ClosureFeedbackCellArray, DirectHandle_Code, DirectHandle_FeedbackCell, DirectHandle_FeedbackMetadata,
    DirectHandle_FeedbackVector, DirectHandle_HeapObject, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_PropertyCell, DirectHandle_SharedFunctionInfo, DirectHandle_Symbol, DirectHandle_WeakFixedArray,
    DirectHandle_WeakHomomorphicFixedArray, Handle_BytecodeArray, Handle_FeedbackMetadata, Handle_FeedbackVector,
    Handle_JSObject, Handle_Map, Handle_Symbol, Handle_WeakFixedArray, MapHandles, direct_handle_HeapObject,
    handle_JSObject, handle_JSObject_LocalHeap_ptr, handle_Map, handle_Map_LocalHeap_ptr, handle_WeakFixedArray,
    handle_WeakFixedArray_LocalHeap_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSObject, MaybeDirectHandle_String_, MaybeObjectDirectHandle, MaybeObjectHandle, handle,
    handle_LocalHeap_ptr,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler, load_handler_kind};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::objects::bit_field_group::{BitFieldGroup_Flags_u16, BitFieldGroup_OsrState_u8};
use crate::src::objects::casting::{
    Cast_925b, Cast_ArrayList_Object_Handle, Cast_CodeWrapper_HeapObject_Tagged, Cast_DataHandler_HeapObject_Tagged,
    Cast_JSObject_HeapObject_Tagged, Cast_Map_HeapObject_Tagged, Cast_Name_HeapObject_Tagged,
    Cast_Object_MaybeObject_Tagged, Cast_Smi_MaybeObject_Tagged, Cast_StoreHandler_Object_DirectHandle,
    Cast_Symbol_HeapObject_Tagged, Cast_WeakFixedArray_46c2, Cast_WeakFixedArray_HeapObject_Tagged,
    Cast_WeakFixedArray_Object_Tagged, TrustedCast_Code_Object_Tagged, TrustedCast_Code_Union_Smi_Code_Tagged,
    UncheckedCast_Code_HeapObject,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_ebc1,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsAllocationSite_Tagged_HeapObject, IsCode_Tagged_HeapObject,
    IsDataHandler_Tagged_HeapObject, IsFeedbackCell_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSFunction_Tagged_HeapObject, IsMap_Tagged_HeapObject, IsName_Tagged_HeapObject, IsStoreHandler,
    IsString_Tagged_HeapObject, IsSymbol_Tagged_HeapObject, IsWeakFixedArray_Tagged_HeapObject,
    IsWeakHomomorphicFixedArray_Tagged_HeapObject,
};
use crate::src::objects::instance_type::IsAnyWasmObjectMap;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::{ClearedValue, kClearedWeakValue};
use crate::src::objects::object_predicates::{IsSmi_0_usize, IsSmi_Tagged_Object};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::MemsetTagged_CompressedMaybeObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_CodeWrapper, MakeWeak_HeapObject, MakeWeak_HeapObjectReference, MakeWeak_Map, MakeWeak_PropertyCell,
    Tagged_487e, Tagged_69f1, Tagged_ClearedWeakValue, Tagged_ClosureFeedbackCellArray, Tagged_Code,
    Tagged_FeedbackCell, Tagged_FeedbackMetadata, Tagged_FeedbackVector, Tagged_HeapObject, Tagged_JSObject,
    Tagged_Map, Tagged_MaybeObject, Tagged_Name, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_SimpleNameDictionary,
    Tagged_Smi, Tagged_Symbol, Tagged_WeakFixedArray, Tagged_WeakHomomorphicFixedArray, Tagged_Weak_Map,
    Tagged_Weak_PropertyCell,
};
use crate::src::objects::tagged_field::{
    TaggedMember_ClosureFeedbackCellArray, TaggedMember_FeedbackCell, TaggedMember_MaybeObject,
    TaggedMember_SharedFunctionInfo,
};
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, ForInHint, binary_operation_hint, compare_operation_hint, for_in_hint,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector_FeedbackSlotKind, ZoneVector_u16};
use std::mem::offset_of;

impl FeedbackMetadata {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        slot_count: i32,
        create_closure_slot_count: i32,
    ) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).feedback_metadata_map());
        (*this).slot_count_ = slot_count;
        (*this).create_closure_slot_count_ = create_closure_slot_count;
        // Initialize the data section to 0.
        let size = Self::SizeFor(slot_count, create_closure_slot_count);
        let data_size: i32 = size.wrapping_sub(Self::kHeaderSize);
        let data_start: usize = HeapObject::address(this as *const HeapObject).wrapping_add(Self::kHeaderSize as usize);
        rt::memset(data_start as *mut u8 as *mut rt::c_void, 0i32, data_size as usize);
    }

    #[inline]
    pub unsafe fn slot_count_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::Acquire_Load_const_i32(&raw const (*this).slot_count_)
    }

    #[inline]
    pub unsafe fn create_closure_slot_count_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        AsAtomic32::Acquire_Load_const_i32(&raw const (*this).create_closure_slot_count_)
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> i32 {
        let _cmp = CmpLTImpl_u32_u32(index as u32, Self::word_count_const(this) as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(index) < static_cast<unsigned>(word_count())");
        let offset: i32 = Self::kHeaderSize.wrapping_add(index.wrapping_mul(kInt32Size));
        ReadUnalignedValue_i32((this as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: i32) {
        let offset: i32 = Self::kHeaderSize.wrapping_add(index.wrapping_mul(kInt32Size));
        WriteUnalignedValue_i32((this as usize).wrapping_add(offset as usize), value);
    }

    #[inline]
    pub unsafe fn AllocatedSize(this: *mut Self) -> i32 {
        Self::SizeFor(
            Self::slot_count_AcquireLoadTag(this, kAcquireLoad),
            Self::create_closure_slot_count_AcquireLoadTag(this, kAcquireLoad),
        )
    }

    #[inline]
    pub unsafe fn word_count_const(this: *const Self) -> i32 { Self::word_count(Self::slot_count(this)) }

    #[inline]
    pub unsafe fn GetSlotSize(kind: FeedbackSlotKind) -> i32 {
        match kind {
            feedback_slot_kind::kForIn
            | feedback_slot_kind::kInstanceOf
            | feedback_slot_kind::kTypeOf
            | feedback_slot_kind::kCompareOp
            | feedback_slot_kind::kBinaryOp
            | feedback_slot_kind::kLiteral => return 1,
            feedback_slot_kind::kCall
            | feedback_slot_kind::kCloneObject
            | feedback_slot_kind::kJumpLoop
            | feedback_slot_kind::kLoadProperty
            | feedback_slot_kind::kLoadGlobalInsideTypeof
            | feedback_slot_kind::kLoadGlobalNotInsideTypeof
            | feedback_slot_kind::kLoadKeyed
            | feedback_slot_kind::kHasKeyed
            | feedback_slot_kind::kSetNamedSloppy
            | feedback_slot_kind::kSetNamedStrict
            | feedback_slot_kind::kDefineNamedOwn
            | feedback_slot_kind::kDefineKeyedOwn
            | feedback_slot_kind::kStoreGlobalSloppy
            | feedback_slot_kind::kStoreGlobalStrict
            | feedback_slot_kind::kSetKeyedSloppy
            | feedback_slot_kind::kSetKeyedStrict
            | feedback_slot_kind::kStoreInArrayLiteral
            | feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral
            | feedback_slot_kind::kStringAddAndInternalize => return 2,
            feedback_slot_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FeedbackVector {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        length: i32,
        shared_function_info: Tagged_SharedFunctionInfo,
        closure_feedback_cell_array: Tagged_ClosureFeedbackCellArray,
        parent_feedback_cell: Tagged_FeedbackCell,
    ) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).feedback_vector_map());
        (*this).length_ = length;
        (*this).invocation_count_ = atomic_i32::new_i32(0);
        (*this).invocation_count_before_stable_ = atomic_u8::new_u8(0);
        (*this).osr_state_ = FeedbackVector_OsrState::new();
        (*this).flags_ = FeedbackVector_Flags::new();
        TaggedMember_SharedFunctionInfo::ctor(&raw mut (*this).shared_function_info_, witness, shared_function_info);
        TaggedMember_ClosureFeedbackCellArray::ctor(
            &raw mut (*this).closure_feedback_cell_array_,
            witness,
            closure_feedback_cell_array,
        );
        TaggedMember_FeedbackCell::ctor(&raw mut (*this).parent_feedback_cell_, witness, parent_feedback_cell);
        // TODO(leszeks): Initialize based on the feedback metadata.
        MemsetTagged_CompressedMaybeObjectSlot(
            Self::slots_start(this).base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(AllocationWitness::roots(witness).undefined_value()),
            length as usize,
        );
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        *SafeHeapObjectSize::base_value_a903e(&mut Self::length(this)) == 0
    }

    #[inline]
    pub unsafe fn metadata(this: *const Self) -> Tagged_FeedbackMetadata {
        SharedFunctionInfo::feedback_metadata(Self::shared_function_info(this).op_arrow())
    }

    #[inline]
    pub unsafe fn metadata_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> Tagged_FeedbackMetadata {
        SharedFunctionInfo::feedback_metadata_AcquireLoadTag(Self::shared_function_info(this).op_arrow(), kAcquireLoad)
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_d5f9d((*this).length_ as u32)
    }

    #[inline]
    pub unsafe fn invocation_count(this: *const Self) -> i32 {
        __atomic_base_i32_0::load(&raw const (*this).invocation_count_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn invocation_count_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        __atomic_base_i32_0::load(&raw const (*this).invocation_count_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_invocation_count(this: *mut Self, value: i32, p2: RelaxedStoreTag) {
        __atomic_base_i32_0::store(&raw mut (*this).invocation_count_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn clear_invocation_count(this: *mut Self, tag: RelaxedStoreTag) {
        Self::set_invocation_count(this, 0, tag);
    }

    #[inline]
    pub unsafe fn invocation_count_before_stable(this: *const Self) -> u8 {
        __atomic_base_u8_0::load(&raw const (*this).invocation_count_before_stable_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn invocation_count_before_stable_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> u8 {
        __atomic_base_u8_0::load(&raw const (*this).invocation_count_before_stable_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_invocation_count_before_stable(this: *mut Self, value: u8, p2: RelaxedStoreTag) {
        __atomic_base_u8_0::store(
            &raw mut (*this).invocation_count_before_stable_.base.base,
            value,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn osr_state(this: *const Self) -> FeedbackVector_OsrState { (*this).osr_state_ }

    #[inline]
    pub unsafe fn set_osr_state(this: *mut Self, value: FeedbackVector_OsrState) { (*this).osr_state_ = value; }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FeedbackVector_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: FeedbackVector_Flags) { (*this).flags_ = value; }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Tagged_SharedFunctionInfo {
        (*this).shared_function_info_.load()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged_ClosureFeedbackCellArray {
        (*this).closure_feedback_cell_array_.load()
    }

    #[inline]
    pub unsafe fn parent_feedback_cell(this: *const Self) -> Tagged_FeedbackCell {
        (*this).parent_feedback_cell_.load()
    }

    #[inline]
    pub unsafe fn raw_feedback_slots_i32(this: *const Self, i: i32, p2: RelaxedLoadTag) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::Relaxed_Load(
            (Self::raw_feedback_slots_const(this) as *const TaggedMember_MaybeObject).offset(i as isize),
        )
    }

    #[inline]
    pub unsafe fn set_raw_feedback_slots(
        this: *mut Self,
        i: i32,
        value: Tagged_MaybeObject,
        p3: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::Relaxed_Store(
            (Self::raw_feedback_slots(this) as *mut TaggedMember_MaybeObject).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn osr_urgency(this: *const Self) -> i32 { Self::osr_state(this).osr_urgency() as i32 }

    #[inline]
    pub unsafe fn set_osr_urgency(this: *mut Self, urgency: i32) {
        Self::set_osr_state(this, Self::osr_state(this).with_osr_urgency(urgency as u32));
    }

    #[inline]
    pub unsafe fn reset_osr_urgency(this: *mut Self) { Self::set_osr_urgency(this, 0); }

    #[inline]
    pub unsafe fn maybe_has_optimized_osr_code(this: *const Self) -> bool {
        Self::maybe_has_maglev_osr_code(this) || Self::maybe_has_turbofan_osr_code(this)
    }

    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(this: *const Self) -> bool {
        Self::osr_state(this).maybe_has_maglev_osr_code()
    }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(this: *const Self) -> bool {
        Self::osr_state(this).maybe_has_turbofan_osr_code()
    }

    #[inline]
    pub unsafe fn set_maybe_has_optimized_osr_code(this: *mut Self, value: bool, code_kind: CodeKind) {
        if code_kind == code_kind::MAGLEV {
            rt::check!((*v8_flags.p()).maglev_osr.to_bool(), V8_Fatal, c"v8_flags.maglev_osr");
            Self::set_osr_state(this, Self::osr_state(this).with_maybe_has_maglev_osr_code(value));
        } else {
            let _cmp = CmpEQImpl_CodeKind_CodeKind(code_kind, code_kind::TURBOFAN_JS);
            rt::check!(_cmp, V8_Fatal, c"code_kind == CodeKind::TURBOFAN_JS");
            Self::set_osr_state(this, Self::osr_state(this).with_maybe_has_turbofan_osr_code(value));
        }
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(this: *const Self) -> bool {
        Self::flags(this).interrupt_budget_reset_by_ic_change()
    }

    #[inline]
    pub unsafe fn set_interrupt_budget_reset_by_ic_change(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_interrupt_budget_reset_by_ic_change(value));
    }

    #[inline]
    pub unsafe fn tiering_in_progress(this: *const Self) -> bool { Self::flags(this).tiering_in_progress() }

    #[inline]
    pub unsafe fn GetOptimizedOsrCode(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Handle_BytecodeArray,
        slot: FeedbackSlot,
    ) -> optional_Tagged_Code {
        // Since this is only called in the main thread, we don't need to take the
        // mutex for reading.
        let maybe_code = Self::Get(this, slot);
        if maybe_code.base.IsCleared() {
            return optional_Tagged_Code::new();
        }
        let code = CodeWrapper::code(
            Cast_CodeWrapper_HeapObject_Tagged(maybe_code.base.GetHeapObject(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        if !Code::marked_for_deoptimization(code.op_arrow()) {
            return optional_Tagged_Code::new_Tagged_Code_0(code);
        }
        {
            // Clear the cached Code object if deoptimized.
            // TODO(jgruber): Add tracing.
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access(isolate)));
            Self::Set(this, slot, Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()), UPDATE_WRITE_BARRIER);
        }
        // RecomputeOptimizedOsrCodeFlags can take the mutex again, so it has to run
        // after releasing it above.
        if !bytecode.base.is_null() {
            Self::RecomputeOptimizedOsrCodeFlags(this, isolate, bytecode);
        }
        optional_Tagged_Code::new()
    }

    #[inline]
    pub unsafe fn RecomputeOptimizedOsrCodeFlags(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode_array: Handle_BytecodeArray,
    ) {
        let mut turbofan: bool = false;
        let mut maglev: bool = false;
        let mut it = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(&raw mut it, bytecode_array, 0);
        let _it = rt::guard(&raw mut it);
        while !BytecodeArrayIterator::done(&raw const it) {
            'next: {
                if BytecodeArrayIterator::current_bytecode(&raw const it) != bytecode::kJumpLoop {
                    break 'next;
                }
                let mut code = Self::GetOptimizedOsrCode(
                    this,
                    isolate,
                    Handle_BytecodeArray::new(),
                    BytecodeArrayIterator::GetSlotOperand(&raw const it, 2),
                );
                if code.to_bool() {
                    turbofan |= Code::is_turbofanned((*optional_Tagged_Code::op_deref(&raw mut code)).op_arrow());
                    maglev |= Code::is_maglevved((*optional_Tagged_Code::op_deref(&raw mut code)).op_arrow());
                }
            }
            BytecodeArrayIterator::Advance(&raw mut it);
        }
        if !maglev && Self::maybe_has_maglev_osr_code(this) {
            Self::set_maybe_has_optimized_osr_code(this, false, code_kind::MAGLEV);
        }
        if !turbofan && Self::maybe_has_turbofan_osr_code(this) {
            Self::set_maybe_has_optimized_osr_code(this, false, code_kind::TURBOFAN_JS);
        }
    }

    // Conversion from an integer index to either a slot or an ic slot.
    // static
    #[inline]
    pub unsafe fn ToSlot(index: isize) -> FeedbackSlot {
        if index == FeedbackSlot::Invalid().ToInt() as isize {
            return FeedbackSlot::new();
        }
        FeedbackSlot::new_i32(index as i32)
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, slot: FeedbackSlot) -> Tagged_MaybeObject {
        let value = Self::raw_feedback_slots_i32(this, Self::GetIndex(slot), kRelaxedLoad);
        value
    }

    #[inline]
    pub unsafe fn closure_feedback_cell(this: *const Self, index: i32) -> Tagged_FeedbackCell {
        TaggedArrayBase_ebc1::get(
            Self::closure_feedback_cell_array(this).op_arrow() as *const TaggedArrayBase_ebc1,
            index as u32,
        )
    }

    #[inline]
    pub unsafe fn SynchronizedGet(this: *const Self, slot: FeedbackSlot) -> Tagged_MaybeObject {
        let i: i32 = slot.ToInt();
        let value = TaggedMember_MaybeObject::Acquire_Load(
            (Self::raw_feedback_slots_const(this) as *const TaggedMember_MaybeObject).offset(i as isize),
        );
        value
    }

    #[inline]
    pub unsafe fn SynchronizedSet(
        this: *mut Self,
        slot: FeedbackSlot,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        let i: i32 = slot.ToInt();
        TaggedMember_MaybeObject::Release_Store(
            (Self::raw_feedback_slots(this) as *mut TaggedMember_MaybeObject).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, slot: FeedbackSlot, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        Self::set_raw_feedback_slots(this, Self::GetIndex(slot), value, kRelaxedStore, mode);
    }

    #[inline]
    pub unsafe fn slots_start(this: *mut Self) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(Self::raw_feedback_slots(this) as *mut TaggedMember_MaybeObject as usize)
    }
}

// Helper function to transform the feedback to BinaryOperationHint.
#[inline]
pub unsafe fn BinaryOperationHintFromFeedback(type_feedback: i32) -> BinaryOperationHint {
    match type_feedback {
        0 /* kNone */ => binary_operation_hint::kNone,
        1 /* kSignedSmall */ => binary_operation_hint::kSignedSmall,
        3 /* kSignedSmallInputs */ => binary_operation_hint::kSignedSmallInputs,
        7 /* kAdditiveSafeInteger */ => binary_operation_hint::kAdditiveSafeInteger,
        15 /* kNumber */ => binary_operation_hint::kNumber,
        31 /* kNumberOrOddball */ => binary_operation_hint::kNumberOrOddball,
        128 /* kString */ => binary_operation_hint::kString,
        384 /* kStringOrStringWrapper */ => binary_operation_hint::kStringOrStringWrapper,
        96 /* kBigInt */ => binary_operation_hint::kBigInt,
        32 /* kBigInt64 */ => binary_operation_hint::kBigInt64,
        _ => binary_operation_hint::kAny,
    }
}

// Helper function to transform the feedback to CompareOperationHint.
pub unsafe fn Is_128(type_feedback: i32) -> bool { (type_feedback & !128) == 0 }

pub unsafe fn Is_384(type_feedback: i32) -> bool { (type_feedback & !384) == 0 }

pub unsafe fn Is_16(type_feedback: i32) -> bool { (type_feedback & !16) == 0 }

pub unsafe fn Is_0(type_feedback: i32) -> bool { (type_feedback & !0) == 0 }

pub unsafe fn Is_3(type_feedback: i32) -> bool { (type_feedback & !3) == 0 }

pub unsafe fn Is_7(type_feedback: i32) -> bool { (type_feedback & !7) == 0 }

pub unsafe fn Is_15(type_feedback: i32) -> bool { (type_feedback & !15) == 0 }

pub unsafe fn Is_12(type_feedback: i32) -> bool { (type_feedback & !12) == 0 }

pub unsafe fn Is_512(type_feedback: i32) -> bool { (type_feedback & !512) == 0 }

pub unsafe fn Is_520(type_feedback: i32) -> bool { (type_feedback & !520) == 0 }

pub unsafe fn Is_1(type_feedback: i32) -> bool { (type_feedback & !1) == 0 }

pub unsafe fn Is_48(type_feedback: i32) -> bool { (type_feedback & !48) == 0 }

pub unsafe fn Is_60(type_feedback: i32) -> bool { (type_feedback & !60) == 0 }

pub unsafe fn Is_64(type_feedback: i32) -> bool { (type_feedback & !64) == 0 }

#[inline]
pub unsafe fn CompareOperationHintFromFeedback(type_feedback: i32) -> CompareOperationHint {
    if Is_0(type_feedback) {
        return compare_operation_hint::kNone;
    }
    if Is_1(type_feedback) {
        return compare_operation_hint::kSignedSmall;
    } else if Is_3(type_feedback) {
        return compare_operation_hint::kNumber;
    } else if Is_7(type_feedback) {
        return compare_operation_hint::kNumberOrBoolean;
    } else if Is_15(type_feedback) {
        return compare_operation_hint::kNumberOrOddball;
    }
    if Is_16(type_feedback) {
        return compare_operation_hint::kInternalizedString;
    } else if Is_48(type_feedback) {
        return compare_operation_hint::kString;
    } else if Is_60(type_feedback) && !Is_12(type_feedback) {
        // Don't return the StringOrOddball feedback for pure oddball comparisons,
        // that would be too confusing.
        return compare_operation_hint::kStringOrOddball;
    }
    if Is_512(type_feedback) {
        return compare_operation_hint::kReceiver;
    } else if Is_520(type_feedback) {
        return compare_operation_hint::kReceiverOrNullOrUndefined;
    }
    if Is_128(type_feedback) {
        return compare_operation_hint::kBigInt64;
    } else if Is_384(type_feedback) {
        return compare_operation_hint::kBigInt;
    }
    if Is_64(type_feedback) {
        return compare_operation_hint::kSymbol;
    }
    compare_operation_hint::kAny
}

// Helper function to transform the feedback to ForInHint.
#[inline]
pub unsafe fn ForInHintFromFeedback(type_feedback: ForInFeedback) -> ForInHint {
    match type_feedback {
        for_in_feedback::kNone => return for_in_hint::kNone,
        for_in_feedback::kEnumCacheKeys => return for_in_hint::kEnumCacheKeys,
        for_in_feedback::kEnumCacheKeysAndIndices => return for_in_hint::kEnumCacheKeysAndIndices,
        for_in_feedback::kEnumeratorHolder | for_in_feedback::kAny => return for_in_hint::kAny,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl FeedbackVector {
    #[inline]
    pub unsafe fn UninitializedSentinel(isolate: *mut Isolate) -> DirectHandle_Symbol {
        DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::uninitialized_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    #[inline]
    pub unsafe fn MegamorphicSentinel(isolate: *mut Isolate) -> Handle_Symbol {
        FactoryBase_Factory::megamorphic_symbol(Isolate::factory(isolate) as *mut FactoryBase_Factory)
    }

    #[inline]
    pub unsafe fn MegaDOMSentinel(isolate: *mut Isolate) -> DirectHandle_Symbol {
        DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::mega_dom_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    #[inline]
    pub unsafe fn RawUninitializedSentinel(isolate: *mut Isolate) -> Tagged_Symbol {
        Tagged_Symbol::new_ReadOnly_Symbol(ReadOnlyRoots::new_Isolate_ptr(isolate).uninitialized_symbol())
    }
}

impl FeedbackMetadataIterator {
    #[inline]
    pub unsafe fn HasNext(this: *const Self) -> bool {
        (*this).next_slot_.ToInt() < FeedbackMetadata::slot_count(Self::metadata(this).op_arrow())
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> FeedbackSlot {
        (*this).cur_slot_ = (*this).next_slot_;
        (*this).slot_kind_ = FeedbackMetadata::GetKind(Self::metadata(this).op_arrow(), (*this).cur_slot_);
        (*this).next_slot_ = FeedbackSlot::new_i32((*this).next_slot_.ToInt().wrapping_add(Self::entry_size(this)));
        (*this).cur_slot_
    }

    #[inline]
    pub unsafe fn entry_size(this: *const Self) -> i32 { FeedbackMetadata::GetSlotSize(Self::kind(this)) }
}

impl NexusConfig {
    pub unsafe fn NewHandle_JSObject(self, object: Tagged_JSObject) -> Handle_JSObject {
        if self.mode() as i32 == Self::MainThread as i32 {
            return handle_JSObject(object, self.isolate_);
        }
        handle_JSObject_LocalHeap_ptr(object, self.local_heap_)
    }

    pub unsafe fn NewHandle_Map(self, object: Tagged_Map) -> Handle_Map {
        if self.mode() as i32 == Self::MainThread as i32 {
            return handle_Map(object, self.isolate_);
        }
        handle_Map_LocalHeap_ptr(object, self.local_heap_)
    }

    pub unsafe fn NewHandle_WeakFixedArray(self, object: Tagged_WeakFixedArray) -> Handle_WeakFixedArray {
        if self.mode() as i32 == Self::MainThread as i32 {
            return handle_WeakFixedArray(object, self.isolate_);
        }
        handle_WeakFixedArray_LocalHeap_ptr(object, self.local_heap_)
    }

    #[inline]
    pub unsafe fn GetFeedback(self, vector: Tagged_FeedbackVector, slot: FeedbackSlot) -> Tagged_MaybeObject {
        FeedbackVector::SynchronizedGet(vector.op_arrow(), slot)
    }

    #[inline]
    pub unsafe fn SetFeedback(
        self,
        vector: Tagged_FeedbackVector,
        slot: FeedbackSlot,
        feedback: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        FeedbackVector::SynchronizedSet(vector.op_arrow(), slot, feedback, mode);
    }
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn UninitializedSentinel(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_Symbol(
            FeedbackVector::UninitializedSentinel((*Self::config(this)).isolate()).op_deref(),
        )
    }

    #[inline]
    pub unsafe fn MegamorphicSentinel(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_Symbol(FeedbackVector::MegamorphicSentinel((*Self::config(this)).isolate()).op_deref())
    }

    #[inline]
    pub unsafe fn MegaDOMSentinel(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_Symbol(FeedbackVector::MegaDOMSentinel((*Self::config(this)).isolate()).op_deref())
    }

    #[inline]
    pub unsafe fn FromHandle(this: *const Self, slot: MaybeObjectDirectHandle) -> Tagged_MaybeObject {
        if slot.is_null() { Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()) } else { slot.op_deref() }
    }

    #[inline]
    pub unsafe fn ToHandle(this: *const Self, value: Tagged_MaybeObject) -> MaybeObjectHandle {
        if value.base.IsCleared() {
            MaybeObjectHandle::new()
        } else {
            NexusConfig::NewHandle(Self::config(this), value)
        }
    }

    #[inline]
    pub unsafe fn GetFeedback(this: *const Self) -> Tagged_MaybeObject {
        let pair = Self::GetFeedbackPair(this);
        pair.first
    }

    #[inline]
    pub unsafe fn GetFeedbackExtra(this: *const Self) -> Tagged_MaybeObject {
        let pair = Self::GetFeedbackPair(this);
        pair.second
    }

    #[inline]
    pub unsafe fn GetFeedbackPair(this: *const Self) -> pair_2964 {
        if (*Self::config(this)).mode() as i32 == NexusConfig::BackgroundThread as i32
            && __optional_storage_base_da23::has_value(
                &raw const (*(this as *mut Self)).feedback_cache_.base.base.base.base.base,
            )
        {
            return make_pair_5506(
                Self::FromHandle(
                    this,
                    MaybeObjectDirectHandle::new_MaybeObjectHandle(
                        (*optional_209d::op_arrow(&raw mut (*(this as *mut Self)).feedback_cache_)).first,
                    ),
                ),
                Self::FromHandle(
                    this,
                    MaybeObjectDirectHandle::new_MaybeObjectHandle(
                        (*optional_209d::op_arrow(&raw mut (*(this as *mut Self)).feedback_cache_)).second,
                    ),
                ),
            );
        }
        let pair: pair_2964 = if FeedbackMetadata::GetSlotSize(Self::kind(this)) == 2 {
            NexusConfig::GetFeedbackPair(Self::config(this), Self::vector(this), Self::slot(this))
        } else {
            make_pair_5506(
                (*Self::config(this)).GetFeedback(Self::vector(this), Self::slot(this)),
                Tagged_MaybeObject::new(),
            )
        };
        if (*Self::config(this)).mode() as i32 == NexusConfig::BackgroundThread as i32
            && !__optional_storage_base_da23::has_value(
                &raw const (*(this as *mut Self)).feedback_cache_.base.base.base.base.base,
            )
        {
            optional_209d::op_assign_ec2f(
                &raw mut (*(this as *mut Self)).feedback_cache_,
                &mut make_pair_8b0c(Self::ToHandle(this, pair.first), Self::ToHandle(this, pair.second)),
            );
        }
        pair
    }

    #[inline]
    pub unsafe fn SetFeedback_Smi(this: *mut Self, feedback: Tagged_Smi, mode: WriteBarrierMode) {
        (*Self::config(this)).SetFeedback(
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Smi(feedback),
            mode,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_MaybeObject(this: *mut Self, feedback: Tagged_MaybeObject, mode: WriteBarrierMode) {
        (*Self::config(this)).SetFeedback(Self::vector(this), Self::slot(this), feedback, mode);
    }

    #[inline]
    pub unsafe fn SetFeedback_ClearedWeakValue_Smi(
        this: *mut Self,
        feedback: Tagged_ClearedWeakValue,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_Smi,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_ClearedWeakValue(feedback),
            mode,
            Tagged_MaybeObject::new_Smi(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_ClearedWeakValue_MaybeObject(
        this: *mut Self,
        feedback: Tagged_ClearedWeakValue,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_ClearedWeakValue(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_Name_WeakFixedArray(
        this: *mut Self,
        feedback: Tagged_Name,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_WeakFixedArray,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Name(feedback),
            mode,
            Tagged_MaybeObject::new_WeakFixedArray(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_Smi_MaybeObject(
        this: *mut Self,
        feedback: Tagged_Smi,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Smi(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_MaybeObject_ClearedWeakValue(
        this: *mut Self,
        feedback: Tagged_MaybeObject,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_ClearedWeakValue,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            feedback,
            mode,
            Tagged_MaybeObject::new_ClearedWeakValue(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_MaybeObject_Smi(
        this: *mut Self,
        feedback: Tagged_MaybeObject,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_Smi,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            feedback,
            mode,
            Tagged_MaybeObject::new_Smi(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_MaybeObject_MaybeObject(
        this: *mut Self,
        feedback: Tagged_MaybeObject,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            feedback,
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_Weak_Map_Name(
        this: *mut Self,
        feedback: Tagged_Weak_Map,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_Name,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Weak_Map(feedback),
            mode,
            Tagged_MaybeObject::new_Name(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_Weak_Map_MaybeObject(
        this: *mut Self,
        feedback: Tagged_Weak_Map,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Weak_Map(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_Weak_PropertyCell_MaybeObject(
        this: *mut Self,
        feedback: Tagged_Weak_PropertyCell,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Weak_PropertyCell(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_WeakFixedArray_ClearedWeakValue(
        this: *mut Self,
        feedback: Tagged_WeakFixedArray,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_ClearedWeakValue,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_WeakFixedArray(feedback),
            mode,
            Tagged_MaybeObject::new_ClearedWeakValue(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_WeakFixedArray_MaybeObject(
        this: *mut Self,
        feedback: Tagged_WeakFixedArray,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_WeakFixedArray(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedback_23a8(
        this: *mut Self,
        feedback: Tagged_WeakHomomorphicFixedArray,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackPair(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_WeakHomomorphicFixedArray(feedback),
            mode,
            feedback_extra,
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedbackExtra_SimpleNameDictionary(
        this: *mut Self,
        feedback_extra: Tagged_SimpleNameDictionary,
        mode_extra: WriteBarrierMode,
    ) {
        NexusConfig::SetFeedbackExtra(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_SimpleNameDictionary(feedback_extra),
            mode_extra,
        );
    }

    #[inline]
    pub unsafe fn SetFeedbackExtra_Smi(this: *mut Self, feedback_extra: Tagged_Smi, mode_extra: WriteBarrierMode) {
        NexusConfig::SetFeedbackExtra(
            Self::config(this),
            Self::vector(this),
            Self::slot(this),
            Tagged_MaybeObject::new_Smi(feedback_extra),
            mode_extra,
        );
    }

    pub unsafe fn IterateMapsWithUnclearedHandler_Lambda(
        this: *const Self,
        function: JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda,
    ) {
        // We don't need DisallowGarbageCollection here: accessing it.map() and
        // it.handle() is safe between it.Advance() and a potential GC call in
        // function(). The it itself is not invalidated, since it holds the
        // polymorphic array by handle.
        // TODO(370727490): Make the FeedbackIterator GC safe (e.g. look up
        // map/handler in the feedback array on-demand).
        {
            let mut it = rt::room!(FeedbackIterator);
            FeedbackIterator::ctor(&raw mut it, this);
            while !FeedbackIterator::done(&raw mut it) {
                let map =
                    DirectHandle_Map::new_Map((*Self::config(this)).NewHandle_Map(FeedbackIterator::map(&raw mut it)));
                let handler_obj = FeedbackIterator::handler(&raw mut it);
                if !handler_obj.base.IsCleared() {
                    JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda::call(
                        &raw const function,
                        map,
                        MaybeObjectDirectHandle::new_MaybeObjectHandle(NexusConfig::NewHandle(
                            Self::config(this),
                            handler_obj,
                        )),
                    );
                }
                FeedbackIterator::Advance(&raw mut it);
            }
        }
    }

    #[inline]
    pub unsafe fn GetLoadICHandlerForStorageOffset(storage_offset: i32, is_inobject: bool, is_double: bool) -> Builtin {
        if is_double {
            return builtin::LoadICDoubleFieldBaseline;
        }
        if is_inobject {
            let in_object_index = storage_offset.wrapping_sub(JSObject::kHeaderSize / kTaggedSize) as u32;
            // Currently we have eight handlers that support loading in-object field
            // with fixed index 0~7.
            let kMaxIndex: u32 = 7;
            if in_object_index > kMaxIndex {
                return builtin::LoadICInObjectNonDoubleFieldBaseline;
            }
            let builtin_id = (builtin::LoadICInObjectNonDoubleFieldBaseline as u32)
                .wrapping_add(in_object_index)
                .wrapping_add(1) as i32;
            builtin_id
        } else {
            let out_of_object_index =
                storage_offset.wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray() / kTaggedSize) as u32;
            // Currently we have four handlers that support loading out-of-object
            // field with fixed index 0~3.
            let kMaxIndex: u32 = 3;
            if out_of_object_index > kMaxIndex {
                return builtin::LoadICOutOfObjectNonDoubleFieldBaseline;
            }
            let builtin_id = (builtin::LoadICOutOfObjectNonDoubleFieldBaseline as u32)
                .wrapping_add(out_of_object_index)
                .wrapping_add(1) as i32;
            builtin_id
        }
    }
}

impl FeedbackVectorSpec {
    pub unsafe fn AddSlot(this: *mut Self, kind: FeedbackSlotKind) -> FeedbackSlot {
        let slot = Self::slot_count(this);
        let entries_per_slot = FeedbackMetadata::GetSlotSize(kind);
        Self::append(this, kind);
        for _ in 1..entries_per_slot {
            Self::append(this, feedback_slot_kind::kInvalid);
        }
        FeedbackSlot::new_i32(slot)
    }
}

pub unsafe fn IsPropertyNameFeedback(feedback: Tagged_MaybeObject) -> bool {
    let mut heap_object = Tagged_HeapObject::new();
    if !feedback.base.GetHeapObjectIfStrong(&raw mut heap_object) {
        return false;
    }
    if IsString_Tagged_HeapObject(heap_object) {
        return true;
    }
    if !IsSymbol_Tagged_HeapObject(heap_object) {
        return false;
    }
    let symbol = Cast_Symbol_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
    let roots = GetReadOnlyRoots();
    symbol.base.base.op_ne_1_usize(roots.uninitialized_symbol().base.base.base)
        && symbol.base.base.op_ne_1_usize(roots.mega_dom_symbol().base.base.base)
        && symbol.base.base.op_ne_1_usize(roots.megamorphic_symbol().base.base.base)
}

pub unsafe fn op_shl(os: *mut ostream, kind: FeedbackSlotKind) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, FeedbackMetadata::Kind2String(kind))
}

impl FeedbackMetadata {
    pub unsafe fn GetKind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        let index = BitSetComputer_FeedbackSlotKind_5_32_u32::index(0, slot.ToInt());
        let data = Self::get(this, index);
        BitSetComputer_FeedbackSlotKind_5_32_u32::decode(data as u32, slot.ToInt())
    }

    pub unsafe fn SetKind(this: *mut Self, slot: FeedbackSlot, kind: FeedbackSlotKind) {
        let index = BitSetComputer_FeedbackSlotKind_5_32_u32::index(0, slot.ToInt());
        let data = Self::get(this, index);
        let new_data = BitSetComputer_FeedbackSlotKind_5_32_u32::encode(data as u32, slot.ToInt(), kind) as i32;
        Self::set(this, index, new_data);
    }

    pub unsafe fn GetCreateClosureParameterCount(this: *const Self, index: i32) -> u16 {
        let offset: i32 = Self::kHeaderSize
            .wrapping_add(Self::word_count_const(this).wrapping_mul(kInt32Size))
            .wrapping_add(index.wrapping_mul(kUInt16Size));
        HeapObject::ReadField_u16(this as *const HeapObject, offset as usize)
    }

    pub unsafe fn SetCreateClosureParameterCount(this: *mut Self, index: i32, parameter_count: u16) {
        let offset: i32 = Self::kHeaderSize
            .wrapping_add(Self::word_count_const(this).wrapping_mul(kInt32Size))
            .wrapping_add(index.wrapping_mul(kUInt16Size));
        HeapObject::WriteField_u16(this as *const HeapObject, offset as usize, parameter_count);
    }

    // static
    pub unsafe fn New_Isolate(isolate: *mut Isolate, spec_: *const FeedbackVectorSpec) -> Handle_FeedbackMetadata {
        let factory = Isolate::factory(isolate);
        let slot_count = FeedbackVectorSpec::slot_count(spec_);
        let create_closure_slot_count = FeedbackVectorSpec::create_closure_slot_count(spec_);
        if slot_count == 0 && create_closure_slot_count == 0 {
            return FactoryBase_Factory::empty_feedback_metadata(factory as *mut FactoryBase_Factory);
        }
        let metadata = FactoryBase_Factory::NewFeedbackMetadata(
            factory as *mut FactoryBase_Factory,
            slot_count,
            create_closure_slot_count,
            allocation_type::kOld,
        );
        // Initialize the slots. The raw data section has already been pre-zeroed in
        // NewFeedbackMetadata.
        for i in 0..slot_count {
            let slot = FeedbackSlot::new_i32(i);
            let kind = FeedbackVectorSpec::GetKind(spec_, slot);
            Self::SetKind(metadata.op_arrow().op_arrow(), slot, kind);
        }
        for i in 0..create_closure_slot_count {
            let parameter_count = FeedbackVectorSpec::GetCreateClosureParameterCount(spec_, i);
            Self::SetCreateClosureParameterCount(metadata.op_arrow().op_arrow(), i, parameter_count);
        }
        metadata
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        spec_: *const FeedbackVectorSpec,
    ) -> Handle_FeedbackMetadata {
        let factory = LocalIsolate::factory(isolate);
        let slot_count = FeedbackVectorSpec::slot_count(spec_);
        let create_closure_slot_count = FeedbackVectorSpec::create_closure_slot_count(spec_);
        if slot_count == 0 && create_closure_slot_count == 0 {
            return FactoryBase_LocalFactory::empty_feedback_metadata(factory as *mut FactoryBase_LocalFactory);
        }
        let metadata = FactoryBase_LocalFactory::NewFeedbackMetadata(
            factory as *mut FactoryBase_LocalFactory,
            slot_count,
            create_closure_slot_count,
            allocation_type::kOld,
        );
        // Initialize the slots. The raw data section has already been pre-zeroed in
        // NewFeedbackMetadata.
        for i in 0..slot_count {
            let slot = FeedbackSlot::new_i32(i);
            let kind = FeedbackVectorSpec::GetKind(spec_, slot);
            Self::SetKind(metadata.op_arrow().op_arrow(), slot, kind);
        }
        for i in 0..create_closure_slot_count {
            let parameter_count = FeedbackVectorSpec::GetCreateClosureParameterCount(spec_, i);
            Self::SetCreateClosureParameterCount(metadata.op_arrow().op_arrow(), i, parameter_count);
        }
        metadata
    }

    pub unsafe fn SpecDiffersFrom(this: *const Self, other_spec: *const FeedbackVectorSpec) -> bool {
        if FeedbackVectorSpec::slot_count(other_spec) != Self::slot_count(this) {
            return true;
        }
        let slots = Self::slot_count(this);
        let mut i: i32 = 0;
        while i < slots {
            let slot = FeedbackSlot::new_i32(i);
            let kind = Self::GetKind(this, slot);
            let entry_size = Self::GetSlotSize(kind);
            if kind != FeedbackVectorSpec::GetKind(other_spec, slot) {
                return true;
            }
            i = i.wrapping_add(entry_size);
        }
        false
    }

    pub unsafe fn Kind2String(kind: FeedbackSlotKind) -> *const i8 {
        match kind {
            feedback_slot_kind::kInvalid => return c"Invalid".as_ptr(),
            feedback_slot_kind::kCall => return c"Call".as_ptr(),
            feedback_slot_kind::kLoadProperty => return c"LoadProperty".as_ptr(),
            feedback_slot_kind::kLoadGlobalInsideTypeof => return c"LoadGlobalInsideTypeof".as_ptr(),
            feedback_slot_kind::kLoadGlobalNotInsideTypeof => return c"LoadGlobalNotInsideTypeof".as_ptr(),
            feedback_slot_kind::kLoadKeyed => return c"LoadKeyed".as_ptr(),
            feedback_slot_kind::kHasKeyed => return c"HasKeyed".as_ptr(),
            feedback_slot_kind::kSetNamedSloppy => return c"SetNamedSloppy".as_ptr(),
            feedback_slot_kind::kSetNamedStrict => return c"SetNamedStrict".as_ptr(),
            feedback_slot_kind::kDefineNamedOwn => return c"DefineNamedOwn".as_ptr(),
            feedback_slot_kind::kDefineKeyedOwn => return c"DefineKeyedOwn".as_ptr(),
            feedback_slot_kind::kStoreGlobalSloppy => return c"StoreGlobalSloppy".as_ptr(),
            feedback_slot_kind::kStoreGlobalStrict => return c"StoreGlobalStrict".as_ptr(),
            feedback_slot_kind::kSetKeyedSloppy => return c"StoreKeyedSloppy".as_ptr(),
            feedback_slot_kind::kSetKeyedStrict => return c"StoreKeyedStrict".as_ptr(),
            feedback_slot_kind::kStoreInArrayLiteral => return c"StoreInArrayLiteral".as_ptr(),
            feedback_slot_kind::kBinaryOp => return c"BinaryOp".as_ptr(),
            feedback_slot_kind::kCompareOp => return c"CompareOp".as_ptr(),
            feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral => return c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            feedback_slot_kind::kLiteral => return c"Literal".as_ptr(),
            feedback_slot_kind::kForIn => return c"ForIn".as_ptr(),
            feedback_slot_kind::kInstanceOf => return c"InstanceOf".as_ptr(),
            feedback_slot_kind::kTypeOf => return c"TypeOf".as_ptr(),
            feedback_slot_kind::kCloneObject => return c"CloneObject".as_ptr(),
            feedback_slot_kind::kJumpLoop => return c"JumpLoop".as_ptr(),
            feedback_slot_kind::kStringAddAndInternalize => return c"StringAddAndInternalize".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FeedbackVector {
    pub unsafe fn GetKind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        FeedbackMetadata::GetKind(Self::metadata(this).op_arrow(), slot)
    }

    pub unsafe fn GetKind_AcquireLoadTag(
        this: *const Self,
        slot: FeedbackSlot,
        tag: AcquireLoadTag,
    ) -> FeedbackSlotKind {
        FeedbackMetadata::GetKind(Self::metadata_AcquireLoadTag(this, tag).op_arrow(), slot)
    }
}

impl ClosureFeedbackCellArray {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
        allocation: AllocationType,
    ) -> DirectHandle_ClosureFeedbackCellArray {
        let int_length = FeedbackMetadata::create_closure_slot_count(
            SharedFunctionInfo::feedback_metadata(shared.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        if int_length == 0 {
            return DirectHandle_ClosureFeedbackCellArray::new_ClosureFeedbackCellArray(
                FactoryBase_Factory::empty_closure_feedback_cell_array(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ),
            );
        }
        let length = int_length as u32;
        // Pre-allocate the cells s.t. we can initialize `result` without further
        // allocation.
        let mut cells = DirectHandleVector_FeedbackCell::new_Isolate(isolate);
        let _cells = rt::guard(&raw mut cells);
        DirectHandleVector_FeedbackCell::reserve(&raw mut cells, length as usize);
        for i in 0..length {
            let cell = Factory::NewNoClosuresCell(Isolate::factory(isolate));
            let parameter_count = FeedbackMetadata::GetCreateClosureParameterCount(
                SharedFunctionInfo::feedback_metadata(shared.op_arrow().op_arrow().op_arrow()).op_arrow(),
                i as i32,
            );
            let initial_code = Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy);
            HeapObject::AllocateAndInstallJSDispatchHandle_FeedbackCell(
                cell,
                offset_of!(FeedbackCell, dispatch_handle_),
                isolate,
                parameter_count,
                DirectHandle_Code::new_Code(initial_code),
                UPDATE_WRITE_BARRIER,
            );
            DirectHandleVector_FeedbackCell::push_back(&raw mut cells, cell);
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result =
            TaggedArrayBase_ebc1::Allocate_Isolate(isolate, length, &raw mut no_gc, allocation, AllocationHint::new());
        for i in 0..length {
            TaggedArrayBase_ebc1::set(
                result.op_arrow().op_arrow() as *mut TaggedArrayBase_ebc1,
                i,
                (*DirectHandleVector_FeedbackCell::op_index(&raw mut cells, i as usize)).op_deref(),
                TaggedArrayBase_ebc1::kDefaultMode,
            );
        }
        DirectHandle_ClosureFeedbackCellArray::new_ClosureFeedbackCellArray(result)
    }
}

impl FeedbackVector {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
        closure_feedback_cell_array: DirectHandle_ClosureFeedbackCellArray,
        parent_feedback_cell: DirectHandle_FeedbackCell,
        is_compiled_scope: *mut IsCompiledScope,
    ) -> Handle_FeedbackVector {
        let factory = Isolate::factory(isolate);
        let feedback_metadata = DirectHandle_FeedbackMetadata::new(
            SharedFunctionInfo::feedback_metadata(shared.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let slot_count = FeedbackMetadata::slot_count(feedback_metadata.op_arrow().op_arrow().op_arrow());
        let vector = Factory::NewFeedbackVector(factory, shared, closure_feedback_cell_array, parent_feedback_cell);
        // Ensure we can skip the write barrier
        let uninitialized_sentinel = Self::UninitializedSentinel(isolate);
        let mut i: i32 = 0;
        while i < slot_count {
            let slot = FeedbackSlot::new_i32(i);
            let kind = FeedbackMetadata::GetKind(feedback_metadata.op_arrow().op_arrow().op_arrow(), slot);
            let entry_size = FeedbackMetadata::GetSlotSize(kind);
            let mut extra_value = Tagged_MaybeObject::new_Symbol(uninitialized_sentinel.op_deref());
            match kind {
                feedback_slot_kind::kLoadGlobalInsideTypeof
                | feedback_slot_kind::kLoadGlobalNotInsideTypeof
                | feedback_slot_kind::kStoreGlobalSloppy
                | feedback_slot_kind::kStoreGlobalStrict => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
                        SKIP_WRITE_BARRIER,
                    );
                }
                feedback_slot_kind::kJumpLoop => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
                        SKIP_WRITE_BARRIER,
                    );
                    Tagged_MaybeObject::op_assign_Smi(&raw mut extra_value, Smi::zero());
                }
                feedback_slot_kind::kForIn
                | feedback_slot_kind::kCompareOp
                | feedback_slot_kind::kBinaryOp
                | feedback_slot_kind::kTypeOf => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_Smi(Smi::zero()),
                        SKIP_WRITE_BARRIER,
                    );
                }
                feedback_slot_kind::kLiteral => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_Smi(Smi::zero()),
                        SKIP_WRITE_BARRIER,
                    );
                }
                feedback_slot_kind::kCall => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_Symbol(uninitialized_sentinel.op_deref()),
                        SKIP_WRITE_BARRIER,
                    );
                    Tagged_MaybeObject::op_assign_Smi(&raw mut extra_value, Smi::zero());
                }
                feedback_slot_kind::kCloneObject
                | feedback_slot_kind::kLoadProperty
                | feedback_slot_kind::kLoadKeyed
                | feedback_slot_kind::kHasKeyed
                | feedback_slot_kind::kSetNamedSloppy
                | feedback_slot_kind::kSetNamedStrict
                | feedback_slot_kind::kDefineNamedOwn
                | feedback_slot_kind::kDefineKeyedOwn
                | feedback_slot_kind::kSetKeyedSloppy
                | feedback_slot_kind::kSetKeyedStrict
                | feedback_slot_kind::kStoreInArrayLiteral
                | feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral
                | feedback_slot_kind::kInstanceOf => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_Symbol(uninitialized_sentinel.op_deref()),
                        SKIP_WRITE_BARRIER,
                    );
                }
                feedback_slot_kind::kStringAddAndInternalize => {
                    Self::Set(
                        vector.op_arrow().op_arrow(),
                        slot,
                        Tagged_MaybeObject::new_Smi(Smi::zero()),
                        SKIP_WRITE_BARRIER,
                    );
                }
                feedback_slot_kind::kInvalid => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            for j in 1..entry_size {
                Self::Set(vector.op_arrow().op_arrow(), slot.WithOffset(j), extra_value, SKIP_WRITE_BARRIER);
            }
            i = i.wrapping_add(entry_size);
        }
        if !Isolate::is_best_effort_code_coverage(isolate) {
            Self::AddToVectorsForProfilingTools(isolate, DirectHandle_FeedbackVector::new_FeedbackVector(vector));
        }
        FeedbackCell::set_value_ReleaseStoreTag(
            parent_feedback_cell.op_arrow().op_arrow().op_arrow(),
            Tagged_69f1::new_FeedbackVector(vector.op_deref()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        vector
    }

    // static
    pub unsafe fn NewForTesting(isolate: *mut Isolate, spec_: *const FeedbackVectorSpec) -> Handle_FeedbackVector {
        let metadata =
            DirectHandle_FeedbackMetadata::new_FeedbackMetadata(FeedbackMetadata::New_Isolate(isolate, spec_));
        let shared = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
            Isolate::factory(isolate),
            MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            builtin::Illegal,
            0,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        // Set the raw feedback metadata to circumvent checks that we are not
        // overwriting existing metadata.
        SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
            shared.op_arrow().op_arrow().op_arrow(),
            Tagged_487e::new_FeedbackMetadata(metadata.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        let closure_feedback_cell_array = ClosureFeedbackCellArray::New(isolate, shared, allocation_type::kYoung);
        let parent_cell = Factory::NewNoClosuresCell(Isolate::factory(isolate));
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow().op_arrow(), isolate);
        Self::New(isolate, shared, closure_feedback_cell_array, parent_cell, &raw mut is_compiled_scope)
    }

    // static
    pub unsafe fn NewWithOneBinarySlotForTesting(zone: *mut Zone, isolate: *mut Isolate) -> Handle_FeedbackVector {
        let mut one_slot = rt::room!(FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(&raw mut one_slot, zone);
        FeedbackVectorSpec::AddBinaryOpICSlot(&raw mut one_slot);
        Self::NewForTesting(isolate, &raw const one_slot)
    }

    // static
    pub unsafe fn NewWithOneCompareSlotForTesting(zone: *mut Zone, isolate: *mut Isolate) -> Handle_FeedbackVector {
        let mut one_slot = rt::room!(FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(&raw mut one_slot, zone);
        FeedbackVectorSpec::AddCompareICSlot(&raw mut one_slot);
        Self::NewForTesting(isolate, &raw const one_slot)
    }

    // static
    pub unsafe fn AddToVectorsForProfilingTools(isolate: *mut Isolate, vector: DirectHandle_FeedbackVector) {
        if !SharedFunctionInfo::IsSubjectToDebugging(
            Self::shared_function_info(vector.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ) {
            return;
        }
        let mut list = DirectHandle_ArrayList::new_ArrayList(Cast_ArrayList_Object_Handle(
            Factory::feedback_vectors_for_profiling_tools(Isolate::factory(isolate)),
            SourceLocation::CurrentIfDebug(),
        ));
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            list,
            DirectHandle_Object::new_FeedbackVector(vector),
            allocation_type::kYoung,
        );
        Isolate::SetFeedbackVectorsForProfilingTools(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(list.op_deref().base.base),
        );
    }

    pub unsafe fn set_tiering_in_progress(this: *mut Self, in_progress: bool) {
        Self::set_flags(this, Self::flags(this).with_tiering_in_progress(in_progress));
    }

    pub unsafe fn SetOptimizedOsrCode(this: *mut Self, isolate: *mut Isolate, slot: FeedbackSlot, code: Tagged_Code) {
        let mut current = Self::GetOptimizedOsrCode(this, isolate, Handle_BytecodeArray::new(), slot);
        if current.to_bool()
            && Code::kind((*optional_Tagged_Code::value(&raw mut current)).op_arrow()) > Code::kind(code.op_arrow())
        {
            return;
        }
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access(isolate)));
        Self::Set(
            this,
            slot,
            Tagged_MaybeObject::new_Weak_CodeWrapper(MakeWeak_CodeWrapper(Code::wrapper(code.op_arrow()))),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_maybe_has_optimized_osr_code(this, true, Code::kind(code.op_arrow()));
    }

    pub unsafe fn osr_tiering_in_progress(this: *mut Self) -> bool { Self::flags(this).osr_tiering_in_progress() }

    pub unsafe fn set_osr_tiering_in_progress(this: *mut Self, osr_in_progress: bool) {
        Self::set_flags(this, Self::flags(this).with_osr_tiering_in_progress(osr_in_progress));
    }

    pub unsafe fn ClearSlots_ClearBehavior(this: *mut Self, isolate: *mut Isolate, behavior: ClearBehavior) -> bool {
        if !SharedFunctionInfo::HasFeedbackMetadata(Self::shared_function_info(this).op_arrow()) {
            return false;
        }
        let uninitialized_sentinel = Tagged_MaybeObject::new_Symbol(Self::RawUninitializedSentinel(isolate));
        let mut feedback_updated: bool = false;
        let no_gc = DisallowGarbageCollection::new();
        let mut iter = FeedbackMetadataIterator::new_Tagged_FeedbackMetadata(Self::metadata(this), no_gc);
        while FeedbackMetadataIterator::HasNext(&raw const iter) {
            let slot = FeedbackMetadataIterator::Next(&raw mut iter);
            let obj = Self::Get(this, slot);
            if obj.base.op_ne_0_usize(uninitialized_sentinel.base) {
                let mut nexus = rt::room!(FeedbackNexus);
                FeedbackNexus::ctor_Tagged_FeedbackVector(
                    &raw mut nexus,
                    isolate,
                    Tagged_FeedbackVector::new_FeedbackVector_ptr(this),
                    slot,
                );
                feedback_updated |= FeedbackNexus::Clear(&raw mut nexus, behavior);
            }
        }
        feedback_updated
    }
}

impl NexusConfig {
    pub unsafe fn NewHandle(this: *const Self, object: Tagged_MaybeObject) -> MaybeObjectHandle {
        if (*this).mode() as i32 == Self::MainThread as i32 {
            return handle(object, (*this).isolate_);
        }
        handle_LocalHeap_ptr(object, (*this).local_heap_)
    }

    pub unsafe fn SetFeedbackPair(
        this: *const Self,
        vector: Tagged_FeedbackVector,
        start_slot: FeedbackSlot,
        feedback: Tagged_MaybeObject,
        mode: WriteBarrierMode,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        rt::check!((*this).can_write(), V8_Fatal, c"can_write()");
        let _cmp = CmpGTImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(vector.op_arrow())),
            start_slot.WithOffset(1).ToInt(),
        );
        rt::check!(_cmp, V8_Fatal, c"vector->length().value() > start_slot.WithOffset(1).ToInt()");
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access((*this).isolate())));
        FeedbackVector::Set(vector.op_arrow(), start_slot, feedback, mode);
        FeedbackVector::Set(vector.op_arrow(), start_slot.WithOffset(1), feedback_extra, mode_extra);
    }

    pub unsafe fn SetFeedbackExtra(
        this: *const Self,
        vector: Tagged_FeedbackVector,
        start_slot: FeedbackSlot,
        feedback_extra: Tagged_MaybeObject,
        mode_extra: WriteBarrierMode,
    ) {
        rt::check!((*this).can_write(), V8_Fatal, c"can_write()");
        let _cmp = CmpGTImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(vector.op_arrow())),
            start_slot.WithOffset(1).ToInt(),
        );
        rt::check!(_cmp, V8_Fatal, c"vector->length().value() > start_slot.WithOffset(1).ToInt()");
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::feedback_vector_access((*this).isolate())));
        FeedbackVector::Set(vector.op_arrow(), start_slot.WithOffset(1), feedback_extra, mode_extra);
    }

    pub unsafe fn GetFeedbackPair(this: *const Self, vector: Tagged_FeedbackVector, slot: FeedbackSlot) -> pair_2964 {
        let mut guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(
            &raw mut guard,
            Isolate::feedback_vector_access((*this).isolate()),
            (*this).mode() as i32 == Self::BackgroundThread as i32,
        );
        let _guard = rt::guard(&raw mut guard);
        let feedback = FeedbackVector::Get(vector.op_arrow(), slot);
        let feedback_extra = FeedbackVector::Get(vector.op_arrow(), slot.WithOffset(1));
        make_pair_ccec(feedback, feedback_extra)
    }
}

impl FeedbackNexus {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, vector: Handle_FeedbackVector, slot: FeedbackSlot) {
        (*this).vector_handle_ = vector;
        (*this).vector_ = Tagged_FeedbackVector::new();
        (*this).slot_ = slot;
        (*this).feedback_cache_ = optional_209d::new();
        (*this).config_ = NexusConfig::FromMainThread(isolate);
        (*this).kind_ = if vector.base.is_null() {
            feedback_slot_kind::kInvalid
        } else {
            FeedbackVector::GetKind(vector.op_arrow().op_arrow(), slot)
        };
    }

    pub unsafe fn ctor_Tagged_FeedbackVector(
        this: *mut Self,
        isolate: *mut Isolate,
        vector: Tagged_FeedbackVector,
        slot: FeedbackSlot,
    ) {
        (*this).vector_handle_ = Handle_FeedbackVector::new();
        (*this).vector_ = vector;
        (*this).slot_ = slot;
        (*this).feedback_cache_ = optional_209d::new();
        (*this).config_ = NexusConfig::FromMainThread(isolate);
        (*this).kind_ = if vector.base.is_null() {
            feedback_slot_kind::kInvalid
        } else {
            FeedbackVector::GetKind(vector.op_arrow(), slot)
        };
    }

    pub unsafe fn ctor_Handle_FeedbackVector(
        this: *mut Self,
        vector: Handle_FeedbackVector,
        slot: FeedbackSlot,
        config: *const NexusConfig,
    ) {
        (*this).vector_handle_ = vector;
        (*this).vector_ = Tagged_FeedbackVector::new();
        (*this).slot_ = slot;
        (*this).kind_ = FeedbackVector::GetKind_AcquireLoadTag(vector.op_arrow().op_arrow(), slot, kAcquireLoad);
        (*this).feedback_cache_ = optional_209d::new();
        (*this).config_ = *config;
    }

    pub unsafe fn CreateArrayOfSize(this: *mut Self, length: u32) -> DirectHandle_WeakFixedArray {
        let array = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
            Isolate::factory((*Self::config(this)).isolate()) as *mut FactoryBase_Factory,
            length,
            allocation_type::kYoung,
        ));
        array
    }

    pub unsafe fn ConfigureUninitialized(this: *mut Self) {
        match Self::kind(this) {
            feedback_slot_kind::kStoreGlobalSloppy
            | feedback_slot_kind::kStoreGlobalStrict
            | feedback_slot_kind::kLoadGlobalNotInsideTypeof
            | feedback_slot_kind::kLoadGlobalInsideTypeof => {
                Self::SetFeedback_ClearedWeakValue_MaybeObject(
                    this,
                    kClearedWeakValue,
                    SKIP_WRITE_BARRIER,
                    Self::UninitializedSentinel(this),
                    SKIP_WRITE_BARRIER,
                );
            }
            feedback_slot_kind::kCloneObject | feedback_slot_kind::kCall => {
                Self::SetFeedback_MaybeObject_Smi(
                    this,
                    Self::UninitializedSentinel(this),
                    SKIP_WRITE_BARRIER,
                    Smi::zero(),
                    SKIP_WRITE_BARRIER,
                );
            }
            feedback_slot_kind::kInstanceOf => {
                Self::SetFeedback_MaybeObject(this, Self::UninitializedSentinel(this), SKIP_WRITE_BARRIER);
            }
            feedback_slot_kind::kSetNamedSloppy
            | feedback_slot_kind::kSetNamedStrict
            | feedback_slot_kind::kSetKeyedSloppy
            | feedback_slot_kind::kSetKeyedStrict
            | feedback_slot_kind::kStoreInArrayLiteral
            | feedback_slot_kind::kDefineNamedOwn
            | feedback_slot_kind::kDefineKeyedOwn
            | feedback_slot_kind::kLoadProperty
            | feedback_slot_kind::kLoadKeyed
            | feedback_slot_kind::kHasKeyed
            | feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral => {
                Self::SetFeedback_MaybeObject_MaybeObject(
                    this,
                    Self::UninitializedSentinel(this),
                    SKIP_WRITE_BARRIER,
                    Self::UninitializedSentinel(this),
                    SKIP_WRITE_BARRIER,
                );
            }
            feedback_slot_kind::kJumpLoop => {
                Self::SetFeedback_ClearedWeakValue_Smi(
                    this,
                    kClearedWeakValue,
                    SKIP_WRITE_BARRIER,
                    Smi::zero(),
                    SKIP_WRITE_BARRIER,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn Clear(this: *mut Self, behavior: ClearBehavior) -> bool {
        let mut feedback_updated: bool = false;
        match Self::kind(this) {
            feedback_slot_kind::kCompareOp
            | feedback_slot_kind::kForIn
            | feedback_slot_kind::kBinaryOp
            | feedback_slot_kind::kTypeOf => {
                if behavior != clear_behavior::kDefault {
                    if !Self::IsCleared(this) {
                        Self::SetFeedback_Smi(this, Smi::zero(), SKIP_WRITE_BARRIER);
                        feedback_updated = true;
                    }
                }
            }
            feedback_slot_kind::kLiteral => {
                if !Self::IsCleared(this) {
                    Self::SetFeedback_Smi(this, Smi::zero(), SKIP_WRITE_BARRIER);
                    feedback_updated = true;
                }
            }
            feedback_slot_kind::kSetNamedSloppy
            | feedback_slot_kind::kSetNamedStrict
            | feedback_slot_kind::kSetKeyedSloppy
            | feedback_slot_kind::kSetKeyedStrict
            | feedback_slot_kind::kStoreInArrayLiteral
            | feedback_slot_kind::kDefineNamedOwn
            | feedback_slot_kind::kDefineKeyedOwn
            | feedback_slot_kind::kLoadProperty
            | feedback_slot_kind::kLoadKeyed
            | feedback_slot_kind::kHasKeyed
            | feedback_slot_kind::kStoreGlobalSloppy
            | feedback_slot_kind::kStoreGlobalStrict
            | feedback_slot_kind::kLoadGlobalNotInsideTypeof
            | feedback_slot_kind::kLoadGlobalInsideTypeof
            | feedback_slot_kind::kCall
            | feedback_slot_kind::kInstanceOf
            | feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral
            | feedback_slot_kind::kCloneObject
            | feedback_slot_kind::kJumpLoop => {
                if !Self::IsCleared(this) {
                    Self::ConfigureUninitialized(this);
                    feedback_updated = true;
                }
            }
            feedback_slot_kind::kStringAddAndInternalize => {
                if behavior != clear_behavior::kDefault {
                    if !Self::IsCleared(this) {
                        Self::SetFeedback_Smi_MaybeObject(
                            this,
                            Smi::zero(),
                            SKIP_WRITE_BARRIER,
                            Self::UninitializedSentinel(this),
                            SKIP_WRITE_BARRIER,
                        );
                        feedback_updated = true;
                    }
                }
            }
            feedback_slot_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        feedback_updated
    }

    pub unsafe fn ConfigureMegamorphic(this: *mut Self) -> bool {
        let sentinel = Self::MegamorphicSentinel(this);
        if Self::GetFeedback(this).base.op_ne_0_usize(sentinel.base) {
            Self::SetFeedback_MaybeObject_ClearedWeakValue(
                this,
                sentinel,
                SKIP_WRITE_BARRIER,
                kClearedWeakValue,
                UPDATE_WRITE_BARRIER,
            );
            return true;
        }
        false
    }

    pub unsafe fn ConfigureHomomorphic(
        this: *mut Self,
        maps: DirectHandle_WeakHomomorphicFixedArray,
        handler: *const MaybeObjectDirectHandle,
    ) {
        Self::SetFeedback_23a8(
            this,
            maps.op_deref(),
            UPDATE_WRITE_BARRIER,
            (*handler).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn ConfigureMegaDOM(this: *mut Self, handler: *const MaybeObjectDirectHandle) {
        let sentinel = Self::MegaDOMSentinel(this);
        Self::SetFeedback_MaybeObject_MaybeObject(
            this,
            sentinel,
            SKIP_WRITE_BARRIER,
            (*handler).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn ConfigureMegamorphic_IcCheckType(this: *mut Self, property_type: IcCheckType) -> bool {
        let sentinel = Self::MegamorphicSentinel(this);
        let maybe_extra = Tagged_MaybeObject::new_Smi(Smi::FromInt(property_type));
        let feedback = Self::GetFeedbackPair(this);
        let update_required: bool =
            feedback.first.base.op_ne_0_usize(sentinel.base) || feedback.second.base.op_ne_0_usize(maybe_extra.base);
        if update_required {
            Self::SetFeedback_MaybeObject_MaybeObject(
                this,
                sentinel,
                SKIP_WRITE_BARRIER,
                maybe_extra,
                SKIP_WRITE_BARRIER,
            );
        }
        update_required
    }

    pub unsafe fn GetFirstMap(this: *const Self) -> Tagged_Map {
        let mut it = rt::room!(FeedbackIterator);
        FeedbackIterator::ctor(&raw mut it, this);
        if !FeedbackIterator::done(&raw mut it) {
            return FeedbackIterator::map(&raw mut it);
        }
        Tagged_Map::new()
    }

    pub unsafe fn ic_state(this: *const Self) -> InlineCacheState {
        let mut feedback = Tagged_MaybeObject::new();
        let mut extra = Tagged_MaybeObject::new();
        let mut t_2: pair_2964 = Self::GetFeedbackPair(this);
        tuple_971a::op_assign_4bf8(&mut tie_a2c3(&raw mut feedback, &raw mut extra), &raw mut t_2);
        match Self::kind(this) {
            feedback_slot_kind::kLiteral => {
                if IsSmi_0_usize(feedback.base) {
                    return inline_cache_state::UNINITIALIZED;
                }
                return inline_cache_state::MONOMORPHIC;
            }
            feedback_slot_kind::kStoreGlobalSloppy
            | feedback_slot_kind::kStoreGlobalStrict
            | feedback_slot_kind::kLoadGlobalNotInsideTypeof
            | feedback_slot_kind::kLoadGlobalInsideTypeof
            | feedback_slot_kind::kJumpLoop => {
                if IsSmi_0_usize(feedback.base) {
                    return inline_cache_state::MONOMORPHIC;
                }
                if !feedback.base.IsCleared() || extra.base.op_ne_0_usize(Self::UninitializedSentinel(this).base) {
                    return inline_cache_state::MONOMORPHIC;
                }
                return inline_cache_state::UNINITIALIZED;
            }
            feedback_slot_kind::kSetNamedSloppy
            | feedback_slot_kind::kSetNamedStrict
            | feedback_slot_kind::kSetKeyedSloppy
            | feedback_slot_kind::kSetKeyedStrict
            | feedback_slot_kind::kStoreInArrayLiteral
            | feedback_slot_kind::kDefineNamedOwn
            | feedback_slot_kind::kDefineKeyedOwn
            | feedback_slot_kind::kLoadProperty
            | feedback_slot_kind::kLoadKeyed
            | feedback_slot_kind::kHasKeyed => {
                if feedback.base.op_eq_0_usize(Self::UninitializedSentinel(this).base) {
                    return inline_cache_state::UNINITIALIZED;
                }
                if feedback.base.op_eq_0_usize(Self::MegamorphicSentinel(this).base) {
                    return inline_cache_state::MEGAMORPHIC;
                }
                if feedback.base.op_eq_0_usize(Self::MegaDOMSentinel(this).base) {
                    return inline_cache_state::MEGADOM;
                }
                if feedback.base.IsWeakOrCleared() {
                    // Don't check if the map is cleared.
                    return inline_cache_state::MONOMORPHIC;
                }
                let mut heap_object = Tagged_HeapObject::new();
                if feedback.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                    if IsWeakFixedArray_Tagged_HeapObject(heap_object) {
                        // Determine state purely by our structure, don't check if the maps
                        // are cleared.
                        return inline_cache_state::POLYMORPHIC;
                    }
                    if IsWeakHomomorphicFixedArray_Tagged_HeapObject(heap_object) {
                        return inline_cache_state::HOMOMORPHIC;
                    }
                    if IsName_Tagged_HeapObject(heap_object) {
                        let extra_object =
                            Tagged_Object::new_TaggedImpl_1_usize(extra.base.GetHeapObjectAssumeStrong().base);
                        let extra_array =
                            Cast_WeakFixedArray_Object_Tagged(extra_object, SourceLocation::CurrentIfDebug());
                        return if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                            &raw const (*extra_array.op_arrow()).base.base,
                        )) > 2
                        {
                            inline_cache_state::POLYMORPHIC
                        } else {
                            inline_cache_state::MONOMORPHIC
                        };
                    }
                }
                // TODO(1393773): Remove once the issue is solved.
                let vector_ptr: usize = Self::vector(this).base.base.ptr();
                Isolate::PushParamsAndDie(
                    (*this).config_.isolate(),
                    c"unexpected feedback vector IC state".as_ptr(),
                    feedback.base.ptr() as *mut rt::c_void,
                    extra.base.ptr() as *mut rt::c_void,
                    vector_ptr as *mut rt::c_void,
                    (*this).slot_.ToInt() as usize as *mut rt::c_void,
                    Self::kind(this) as usize as *mut rt::c_void,
                    vector_ptr.wrapping_add(FeedbackVector::OffsetOfElementAt((*this).slot_.ToInt()) as usize)
                        as *mut rt::c_void,
                );
            }
            feedback_slot_kind::kCall => {
                let mut heap_object = Tagged_HeapObject::new();
                if feedback.base.op_eq_0_usize(Self::MegamorphicSentinel(this).base) {
                    return inline_cache_state::GENERIC;
                } else if feedback.base.IsWeakOrCleared() {
                    if feedback.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                        if IsFeedbackCell_Tagged_HeapObject(heap_object) {
                            return inline_cache_state::POLYMORPHIC;
                        }
                        rt::check!(
                            IsJSFunction_Tagged_HeapObject(heap_object)
                                || IsJSBoundFunction_Tagged_HeapObject(heap_object),
                            V8_Fatal,
                            c"IsJSFunction(heap_object) || IsJSBoundFunction(heap_object)"
                        );
                    }
                    return inline_cache_state::MONOMORPHIC;
                } else if feedback.base.GetHeapObjectIfStrong(&raw mut heap_object)
                    && IsAllocationSite_Tagged_HeapObject(heap_object)
                {
                    return inline_cache_state::MONOMORPHIC;
                }
                let _cmp = CmpEQImpl_6299(feedback, Self::UninitializedSentinel(this));
                rt::check!(_cmp, V8_Fatal, c"feedback == UninitializedSentinel()");
                return inline_cache_state::UNINITIALIZED;
            }
            feedback_slot_kind::kBinaryOp | feedback_slot_kind::kStringAddAndInternalize => {
                let hint = Self::GetBinaryOperationFeedback(this);
                if hint == binary_operation_hint::kNone {
                    return inline_cache_state::UNINITIALIZED;
                } else if hint == binary_operation_hint::kAny {
                    return inline_cache_state::GENERIC;
                }
                return inline_cache_state::MONOMORPHIC;
            }
            feedback_slot_kind::kCompareOp => {
                let hint = Self::GetCompareOperationFeedback(this);
                if hint == compare_operation_hint::kNone {
                    return inline_cache_state::UNINITIALIZED;
                } else if hint == compare_operation_hint::kAny {
                    return inline_cache_state::GENERIC;
                }
                return inline_cache_state::MONOMORPHIC;
            }
            feedback_slot_kind::kForIn => {
                let hint = Self::GetForInFeedback(this);
                if hint == for_in_hint::kNone {
                    return inline_cache_state::UNINITIALIZED;
                } else if hint == for_in_hint::kAny {
                    return inline_cache_state::GENERIC;
                }
                return inline_cache_state::MONOMORPHIC;
            }
            feedback_slot_kind::kTypeOf => {
                if feedback.base.op_eq_1_usize(Smi::zero().base) {
                    return inline_cache_state::UNINITIALIZED;
                } else if feedback.base.op_eq_1_usize(Smi::FromInt(TypeOfFeedback::kAny as i32).base) {
                    return inline_cache_state::MEGAMORPHIC;
                } else if CountPopulation_u32(feedback.base.ToSmi().value() as u32) == 1 {
                    return inline_cache_state::MONOMORPHIC;
                } else {
                    return inline_cache_state::POLYMORPHIC;
                }
            }
            feedback_slot_kind::kInstanceOf => {
                if feedback.base.op_eq_0_usize(Self::UninitializedSentinel(this).base) {
                    return inline_cache_state::UNINITIALIZED;
                } else if feedback.base.op_eq_0_usize(Self::MegamorphicSentinel(this).base) {
                    return inline_cache_state::MEGAMORPHIC;
                }
                return inline_cache_state::MONOMORPHIC;
            }
            feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral => {
                if feedback.base.op_eq_0_usize(Self::UninitializedSentinel(this).base) {
                    return inline_cache_state::UNINITIALIZED;
                } else if feedback.base.IsWeakOrCleared() {
                    // Don't check if the map is cleared.
                    return inline_cache_state::MONOMORPHIC;
                }
                return inline_cache_state::MEGAMORPHIC;
            }
            feedback_slot_kind::kCloneObject => {
                if feedback.base.op_eq_0_usize(Self::UninitializedSentinel(this).base) {
                    return inline_cache_state::UNINITIALIZED;
                }
                if feedback.base.op_eq_0_usize(Self::MegamorphicSentinel(this).base) {
                    return inline_cache_state::MEGAMORPHIC;
                }
                if feedback.base.IsWeakOrCleared() {
                    return inline_cache_state::MONOMORPHIC;
                }
                return inline_cache_state::POLYMORPHIC;
            }
            feedback_slot_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        inline_cache_state::UNINITIALIZED
    }

    pub unsafe fn ic_handler_Tagged_MaybeObject(feedback_extra: Tagged_MaybeObject, kind: FeedbackSlotKind) -> Builtin {
        if kind != feedback_slot_kind::kLoadProperty {
            return builtin::Illegal;
        }
        if IsSmi_0_usize(feedback_extra.base) {
            let handler: i32 = feedback_extra.base.ToSmi().value();
            let handler_kind = base_BitField_Kind_0_4_7db43::decode(handler as u32);
            // LoadField.
            if handler_kind == load_handler_kind::kField {
                let storage_offset = BitField_u32_6_11::decode(handler as u32) as i32;
                let is_inobject = BitField_bool_17_1::decode(handler as u32);
                let is_double = BitField_bool_18_1::decode(handler as u32);
                return Self::GetLoadICHandlerForStorageOffset(storage_offset, is_inobject, is_double);
            }
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            // LoadConstantFromPrototype.
            if feedback_extra.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                if IsDataHandler_Tagged_HeapObject(heap_object) {
                    let handler = Cast_DataHandler_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                    let smi_handler = DataHandler::smi_handler(handler.op_arrow());
                    if IsSmi_Tagged_Object(smi_handler.base) {
                        let value: i32 = smi_handler.base.base.ToSmi().value();
                        if value as u32
                            == base_BitField_Kind_0_4_7db43::encode(load_handler_kind::kConstantFromPrototype)
                        {
                            return builtin::LoadICConstantFromPrototypeBaseline;
                        }
                    }
                } else if IsCode_Tagged_HeapObject(heap_object) {
                    let handler = UncheckedCast_Code_HeapObject(heap_object);
                    if Code::builtin_id(handler.op_arrow()) == builtin::LoadIC_StringLength {
                        return builtin::LoadICStringLengthBaseline;
                    }
                }
            }
        }
        // ICs that are not specialized for a specific handler are considered generic.
        builtin::LoadICGenericBaseline
    }

    pub unsafe fn ic_handler(this: *const Self) -> Builtin {
        Self::ic_handler_Tagged_MaybeObject(Self::GetFeedbackExtra(this), Self::kind(this))
    }

    pub unsafe fn ConfigurePropertyCellMode(this: *mut Self, cell: DirectHandle_PropertyCell) {
        Self::SetFeedback_Weak_PropertyCell_MaybeObject(
            this,
            MakeWeak_PropertyCell(cell.op_deref()),
            UPDATE_WRITE_BARRIER,
            Self::UninitializedSentinel(this),
            SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn ConfigureLexicalVarMode(
        this: *mut Self,
        script_context_index: u32,
        context_slot_index: i32,
        immutable: bool,
    ) -> bool {
        if !BitField_u32_0_12::is_valid(script_context_index)
            || !BitField_u32_12_18::is_valid(context_slot_index as u32)
            || !BitField_bool_30_1::is_valid(immutable)
        {
            return false;
        }
        let config = (BitField_u32_0_12::encode(script_context_index)
            | BitField_u32_12_18::encode(context_slot_index as u32)
            | BitField_bool_30_1::encode(immutable)) as i32;
        Self::SetFeedback_Smi_MaybeObject(
            this,
            Smi::From31BitPattern(config),
            SKIP_WRITE_BARRIER,
            Self::UninitializedSentinel(this),
            SKIP_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn ConfigureHandlerMode(this: *mut Self, handler: *const MaybeObjectDirectHandle) {
        Self::SetFeedback_ClearedWeakValue_MaybeObject(
            this,
            kClearedWeakValue,
            UPDATE_WRITE_BARRIER,
            (*handler).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn ConfigureCloneObject(
        this: *mut Self,
        source_map: DirectHandle_Map,
        handler_handle: *const MaybeObjectHandle,
    ) {
        // TODO(olivf): Introduce a CloneHandler to deal with all the logic of this
        // state machine which is now spread between Runtime_CloneObjectIC_Miss and
        // this method.
        let GetHandler = FeedbackNexus_ConfigureCloneObject_Lambda { handler_handle: *handler_handle };
        let isolate: *mut Isolate = (*Self::config(this)).isolate();
        let mut feedback = DirectHandle_HeapObject::new();
        let maybe_feedback = Self::GetFeedback(this);
        if maybe_feedback.base.IsStrongOrWeak() {
            feedback = direct_handle_HeapObject(maybe_feedback.base.GetHeapObject(), isolate);
        }
        match Self::ic_state(this) {
            inline_cache_state::UNINITIALIZED => {
                // Cache the first map seen which meets the fast case requirements.
                Self::SetFeedback_Weak_Map_MaybeObject(
                    this,
                    MakeWeak_Map(source_map.op_deref()),
                    UPDATE_WRITE_BARRIER,
                    FeedbackNexus_ConfigureCloneObject_Lambda::call(&raw const GetHandler),
                    UPDATE_WRITE_BARRIER,
                );
            }
            inline_cache_state::MONOMORPHIC => {
                if feedback.is_null()
                    || feedback.is_identical_to_Map(source_map)
                    || Map::is_deprecated(
                        Cast_Map_HeapObject_Tagged(feedback.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                {
                    Self::SetFeedback_Weak_Map_MaybeObject(
                        this,
                        MakeWeak_Map(source_map.op_deref()),
                        UPDATE_WRITE_BARRIER,
                        FeedbackNexus_ConfigureCloneObject_Lambda::call(&raw const GetHandler),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // Transition to POLYMORPHIC.
                    let mut array = Self::CreateArrayOfSize(this, 2 * Self::kCloneObjectPolymorphicEntrySize);
                    let raw_array: Tagged_WeakFixedArray = array.op_deref();
                    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                        raw_array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                        0,
                        Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(feedback.op_deref())),
                        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                    );
                    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                        raw_array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                        1,
                        Self::GetFeedbackExtra(this),
                        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                    );
                    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                        raw_array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                        2,
                        Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(source_map.op_deref())),
                        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                    );
                    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                        raw_array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                        3,
                        FeedbackNexus_ConfigureCloneObject_Lambda::call(&raw const GetHandler),
                        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                    );
                    Self::SetFeedback_WeakFixedArray_ClearedWeakValue(
                        this,
                        raw_array,
                        UPDATE_WRITE_BARRIER,
                        kClearedWeakValue,
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            inline_cache_state::POLYMORPHIC => 'switch: {
                let kMaxElements: u32 = ((*v8_flags.p()).max_valid_polymorphic_map_count.to_i32() as u32)
                    .wrapping_mul(Self::kCloneObjectPolymorphicEntrySize);
                let mut array = Cast_WeakFixedArray_46c2(feedback, SourceLocation::CurrentIfDebug());
                let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                let mut i: u32 = 0;
                while i < array_len {
                    let feedback_map = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        i,
                    );
                    if feedback_map.base.IsCleared() {
                        break;
                    }
                    let cached_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                        Cast_Map_HeapObject_Tagged(feedback_map.base.GetHeapObject(), SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                    if cached_map.is_identical_to_Map_DirectHandle_Map(source_map)
                        || Map::is_deprecated(cached_map.op_arrow().op_arrow().op_arrow())
                    {
                        break;
                    }
                    i = i.wrapping_add(Self::kCloneObjectPolymorphicEntrySize);
                }
                if i >= array_len {
                    if i == kMaxElements {
                        // Transition to MEGAMORPHIC.
                        let sentinel = Self::MegamorphicSentinel(this);
                        Self::SetFeedback_MaybeObject_ClearedWeakValue(
                            this,
                            sentinel,
                            SKIP_WRITE_BARRIER,
                            kClearedWeakValue,
                            UPDATE_WRITE_BARRIER,
                        );
                        break 'switch;
                    }
                    // Grow polymorphic feedback array.
                    let new_array =
                        Self::CreateArrayOfSize(this, array_len.wrapping_add(Self::kCloneObjectPolymorphicEntrySize));
                    for j in 0..array_len {
                        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                            new_array.op_arrow().op_arrow().op_arrow()
                                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                            j,
                            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                                array.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                                j,
                            ),
                            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                        );
                    }
                    Self::SetFeedback_WeakFixedArray_ClearedWeakValue(
                        this,
                        new_array.op_deref(),
                        UPDATE_WRITE_BARRIER,
                        kClearedWeakValue,
                        UPDATE_WRITE_BARRIER,
                    );
                    array = new_array;
                }
                TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                    array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                    Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(source_map.op_deref())),
                    TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                );
                TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                    array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i.wrapping_add(1),
                    FeedbackNexus_ConfigureCloneObject_Lambda::call(&raw const GetHandler),
                    TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackNexus_ConfigureCloneObject_Lambda {
    pub handler_handle: MaybeObjectHandle,
}

impl FeedbackNexus_ConfigureCloneObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_MaybeObject {
        if IsSmi_0_usize((*this).handler_handle.op_deref().base) {
            return (*this).handler_handle.op_deref();
        }
        Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObjectReference(Cast_925b(
            (*this).handler_handle.op_deref(),
            SourceLocation::CurrentIfDebug(),
        )))
    }
}

impl FeedbackNexus {
    pub unsafe fn ConfigureStringAddInternalizeCache(this: *mut Self, cache: Tagged_SimpleNameDictionary) {
        // The cache is stored in the extra slot; the binary operation hint in the
        // main slot is left as it is.
        Self::SetFeedbackExtra_SimpleNameDictionary(this, cache, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn GetCallCount(this: *mut Self) -> i32 {
        let call_count = Cast_Object_MaybeObject_Tagged(Self::GetFeedbackExtra(this), SourceLocation::CurrentIfDebug());
        rt::check!(IsSmi_Tagged_Object(call_count), V8_Fatal, c"IsSmi(call_count)");
        let value = Smi::ToInt(call_count) as u32;
        BitField_u32_3_29::decode(value) as i32
    }

    pub unsafe fn SetSpeculationMode(this: *mut Self, mode: SpeculationMode) {
        let call_count = Cast_Object_MaybeObject_Tagged(Self::GetFeedbackExtra(this), SourceLocation::CurrentIfDebug());
        rt::check!(IsSmi_Tagged_Object(call_count), V8_Fatal, c"IsSmi(call_count)");
        let mut count = Smi::ToInt(call_count) as u32;
        count = BitField_SpeculationMode_0_2::update(count, mode);
        Self::SetFeedbackExtra_Smi(this, Smi::FromInt(count as i32), SKIP_WRITE_BARRIER);
    }

    pub unsafe fn NextSpeculationMode(this: *mut Self, mode: SpeculationMode) {
        let cur = Self::GetSpeculationMode(this);
        if cur == speculation_mode::kAllowSpeculation {
            Self::SetSpeculationMode(this, mode);
        } else {
            Self::SetSpeculationMode(this, speculation_mode::kDisallowSpeculation);
        }
    }

    pub unsafe fn GetSpeculationMode(this: *mut Self) -> SpeculationMode {
        let call_count = Cast_Object_MaybeObject_Tagged(Self::GetFeedbackExtra(this), SourceLocation::CurrentIfDebug());
        rt::check!(IsSmi_Tagged_Object(call_count), V8_Fatal, c"IsSmi(call_count)");
        let value = Smi::ToInt(call_count) as u32;
        BitField_SpeculationMode_0_2::decode(value)
    }

    pub unsafe fn GetOptimizedOsrCode(this: *const Self, isolate: IsolateForSandbox) -> optional_Tagged_Code {
        let maybe_code = Self::GetFeedback(this);
        let mut heap_object = Tagged_HeapObject::new();
        if maybe_code.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            let code_wrapper = Cast_CodeWrapper_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
            let code = CodeWrapper::code_AcquireLoadTag(code_wrapper.op_arrow(), isolate, kAcquireLoad);
            if !Code::marked_for_deoptimization(code.op_arrow()) {
                return optional_Tagged_Code::new_Tagged_Code_0(code);
            }
        }
        optional_Tagged_Code::new()
    }

    pub unsafe fn GetCallFeedbackContent(this: *mut Self) -> CallFeedbackContent {
        let call_count = Cast_Object_MaybeObject_Tagged(Self::GetFeedbackExtra(this), SourceLocation::CurrentIfDebug());
        rt::check!(IsSmi_Tagged_Object(call_count), V8_Fatal, c"IsSmi(call_count)");
        let value = Smi::ToInt(call_count) as u32;
        BitField_CallFeedbackContent_2_1::decode(value)
    }

    pub unsafe fn ComputeCallFrequency(this: *mut Self) -> f32 {
        let invocation_count =
            FeedbackVector::invocation_count_RelaxedLoadTag(Self::vector(this).op_arrow(), kRelaxedLoad) as f64;
        let call_count = Self::GetCallCount(this) as f64;
        if invocation_count == 0.0 {
            return 0.0;
        }
        (call_count / invocation_count) as f32
    }

    pub unsafe fn ConfigureMonomorphic(
        this: *mut Self,
        name: DirectHandle_Name,
        receiver_map: DirectHandle_Map,
        handler: *const MaybeObjectDirectHandle,
    ) {
        if Self::kind(this) == feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral {
            Self::SetFeedback_Weak_Map_Name(
                this,
                MakeWeak_Map(receiver_map.op_deref()),
                UPDATE_WRITE_BARRIER,
                name.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else if name.is_null() {
            Self::SetFeedback_Weak_Map_MaybeObject(
                this,
                MakeWeak_Map(receiver_map.op_deref()),
                UPDATE_WRITE_BARRIER,
                (*handler).op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            let array = Self::CreateArrayOfSize(this, 2);
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                0,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(receiver_map.op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                1,
                (*handler).op_deref(),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            Self::SetFeedback_Name_WeakFixedArray(
                this,
                name.op_deref(),
                UPDATE_WRITE_BARRIER,
                array.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn ConfigurePolymorphic(
        this: *mut Self,
        name: DirectHandle_Name,
        maps_and_handlers: *const MapsAndHandlers,
    ) {
        let receiver_count = MapsAndHandlers::size(maps_and_handlers) as u32;
        let array = Self::CreateArrayOfSize(this, receiver_count.wrapping_mul(2));
        let mut insert_at_idx: u32 = 0;
        for current in 0..receiver_count {
            let mut parts = MapsAndHandlers::op_index(maps_and_handlers, current as usize);
            let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
            let handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
            if Map::is_deprecated((*map).op_arrow().op_arrow().op_arrow()) {
                continue;
            }
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                insert_at_idx,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map((*map).op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                insert_at_idx,
                (*handler).op_deref(),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        for current in 0..receiver_count {
            let mut parts_2 = MapsAndHandlers::op_index(maps_and_handlers, current as usize);
            let map: *mut DirectHandle_Map = get_0_55cd(&raw mut parts_2);
            let handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts_2);
            if !Map::is_deprecated((*map).op_arrow().op_arrow().op_arrow()) {
                continue;
            }
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                insert_at_idx,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map((*map).op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                insert_at_idx,
                (*handler).op_deref(),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            insert_at_idx = insert_at_idx.wrapping_add(1);
        }
        if name.is_null() {
            Self::SetFeedback_WeakFixedArray_MaybeObject(
                this,
                array.op_deref(),
                UPDATE_WRITE_BARRIER,
                Self::UninitializedSentinel(this),
                SKIP_WRITE_BARRIER,
            );
        } else {
            Self::SetFeedback_Name_WeakFixedArray(
                this,
                name.op_deref(),
                UPDATE_WRITE_BARRIER,
                array.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn ExtractMaps(this: *const Self, maps: *mut MapHandles) -> i32 {
        let mut found: i32 = 0;
        {
            let mut it = rt::room!(FeedbackIterator);
            FeedbackIterator::ctor(&raw mut it, this);
            while !FeedbackIterator::done(&raw mut it) {
                MapHandles::push_back(
                    maps,
                    DirectHandle_Map::new_Map((*Self::config(this)).NewHandle_Map(FeedbackIterator::map(&raw mut it))),
                );
                found = found.wrapping_add(1);
                FeedbackIterator::Advance(&raw mut it);
            }
        }
        found
    }

    pub unsafe fn ExtractMegaDOMHandler(this: *mut Self) -> MaybeObjectHandle {
        let pair = Self::GetFeedbackPair(this);
        let maybe_handler = pair.second;
        if !maybe_handler.base.IsCleared() {
            let handler = NexusConfig::NewHandle(Self::config(this), maybe_handler);
            return handler;
        }
        MaybeObjectHandle::new()
    }

    pub unsafe fn ExtractHomomorphicHandler(this: *mut Self) -> MaybeObjectDirectHandle {
        let pair = Self::GetFeedbackPair(this);
        let maybe_handler = pair.second;
        if !maybe_handler.base.IsCleared() {
            let handler = MaybeObjectDirectHandle::new_MaybeObjectHandle(NexusConfig::NewHandle(
                Self::config(this),
                maybe_handler,
            ));
            return handler;
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn ExtractMapsAndHandlers(
        this: *const Self,
        maps_and_handlers: *mut MapsAndHandlers,
        map_handler: *mut __Cr_function_fn_c0c0a,
    ) -> i32 {
        let mut found: i32 = 0;
        {
            let mut it = rt::room!(FeedbackIterator);
            FeedbackIterator::ctor(&raw mut it, this);
            while !FeedbackIterator::done(&raw mut it) {
                'next: {
                    let mut map: Handle_Map = (*Self::config(this)).NewHandle_Map(FeedbackIterator::map(&raw mut it));
                    let maybe_handler = FeedbackIterator::handler(&raw mut it);
                    if !maybe_handler.base.IsCleared() {
                        let handler = NexusConfig::NewHandle(Self::config(this), maybe_handler);
                        if __Cr_function_fn_c0c0a::to_bool(map_handler)
                            && !__Cr_function_fn_c0c0a::call(map_handler, map).ToHandle_Map(&raw mut map)
                        {
                            break 'next;
                        }
                        MapsAndHandlers::emplace_back(
                            maps_and_handlers,
                            DirectHandle_Map::new_Map(map),
                            MaybeObjectDirectHandle::new_MaybeObjectHandle(handler),
                        );
                        found = found.wrapping_add(1);
                    }
                }
                FeedbackIterator::Advance(&raw mut it);
            }
        }
        found
    }

    pub unsafe fn FindHandlerForMap(this: *const Self, map: DirectHandle_Map) -> MaybeObjectDirectHandle {
        {
            let mut it = rt::room!(FeedbackIterator);
            FeedbackIterator::ctor(&raw mut it, this);
            while !FeedbackIterator::done(&raw mut it) {
                if FeedbackIterator::map(&raw mut it).base.base.op_eq_1_usize(map.op_deref().base.base)
                    && !FeedbackIterator::handler(&raw mut it).base.IsCleared()
                {
                    return MaybeObjectDirectHandle::new_MaybeObjectHandle(NexusConfig::NewHandle(
                        Self::config(this),
                        FeedbackIterator::handler(&raw mut it),
                    ));
                }
                FeedbackIterator::Advance(&raw mut it);
            }
        }
        MaybeObjectDirectHandle::new()
    }

    pub unsafe fn GetName(this: *const Self) -> Tagged_Name {
        if IsKeyedStoreICKind(Self::kind(this))
            || IsKeyedLoadICKind(Self::kind(this))
            || IsKeyedHasICKind(Self::kind(this))
            || IsDefineKeyedOwnICKind(Self::kind(this))
        {
            let feedback = Self::GetFeedback(this);
            if IsPropertyNameFeedback(feedback) {
                return Cast_Name_HeapObject_Tagged(
                    feedback.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        if IsDefineKeyedOwnPropertyInLiteralKind(Self::kind(this)) {
            let extra = Self::GetFeedbackExtra(this);
            if IsPropertyNameFeedback(extra) {
                return Cast_Name_HeapObject_Tagged(
                    extra.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        Tagged_Name::new()
    }

    pub unsafe fn GetKeyedAccessLoadMode(this: *const Self) -> KeyedAccessLoadMode {
        // TODO(victorgomes): The KeyedAccessLoadMode::kInBounds is doing double duty
        // here. It shouldn't be used for property loads.
        if Self::GetKeyType(this) == ic_check_type::kProperty {
            return keyed_access_load_mode::kInBounds;
        }
        rt::large!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, (*Self::config(this)).isolate());
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        Self::ExtractMapsAndHandlers(this, maps_and_handlers, &mut rt::scoped(__Cr_function_fn_c0c0a::new()).0);
        let mut mode: KeyedAccessLoadMode = keyed_access_load_mode::kInBounds;
        let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
        let end_1 = MapsAndHandlers::end(maps_and_handlers);
        while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let mut parts: pair_DirectHandle_Map_aa6b = begin_1.op_deref();
            let unused_: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
            let handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
            mode = GeneralizeKeyedAccessLoadMode(mode, LoadHandler::GetKeyedAccessLoadMode((*handler).op_deref()));
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
        }
        mode
    }
}

pub unsafe fn BuiltinHasKeyedAccessStoreMode(builtin: Builtin) -> bool {
    match builtin {
        builtin::KeyedStoreIC_SloppyArguments_InBounds
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB
        | builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW
        | builtin::StoreFastElementIC_InBounds
        | builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW
        | builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB
        | builtin::StoreFastElementIC_NoTransitionHandleCOW
        | builtin::ElementsTransitionAndStore_InBounds
        | builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB
        | builtin::ElementsTransitionAndStore_NoTransitionHandleCOW => true,
        _ => false,
    }
}

pub unsafe fn KeyedAccessStoreModeForBuiltin(builtin: Builtin) -> KeyedAccessStoreMode {
    match builtin {
        builtin::KeyedStoreIC_SloppyArguments_InBounds
        | builtin::StoreFastElementIC_InBounds
        | builtin::ElementsTransitionAndStore_InBounds => keyed_access_store_mode::kInBounds,
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW
        | builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW => {
            keyed_access_store_mode::kGrowAndHandleCOW
        }
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB
        | builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB
        | builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB => {
            keyed_access_store_mode::kIgnoreTypedArrayOOB
        }
        builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW
        | builtin::StoreFastElementIC_NoTransitionHandleCOW
        | builtin::ElementsTransitionAndStore_NoTransitionHandleCOW => keyed_access_store_mode::kHandleCOW,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl FeedbackNexus {
    pub unsafe fn GetKeyedAccessStoreMode(this: *const Self) -> KeyedAccessStoreMode {
        let mut mode: KeyedAccessStoreMode = keyed_access_store_mode::kInBounds;
        if Self::GetKeyType(this) == ic_check_type::kProperty {
            return mode;
        }
        rt::large!(maps_and_handlers, MapsAndHandlers);
        MapsAndHandlers::ctor(maps_and_handlers, (*Self::config(this)).isolate());
        let _maps_and_handlers = rt::guard(maps_and_handlers);
        Self::ExtractMapsAndHandlers(this, maps_and_handlers, &mut rt::scoped(__Cr_function_fn_c0c0a::new()).0);
        let mut begin_1 = MapsAndHandlers::begin(maps_and_handlers);
        let end_1 = MapsAndHandlers::end(maps_and_handlers);
        'outer: while MapsAndHandlers_Iterator_::op_ne(&raw mut begin_1, end_1) {
            'next: {
                let mut parts: pair_DirectHandle_Map_aa6b = begin_1.op_deref();
                let unused_: *mut DirectHandle_Map = get_0_55cd(&raw mut parts);
                let maybe_code_handler: *mut MaybeObjectDirectHandle = get_1_54c7(&raw mut parts);
                // The first handler that isn't the slow handler will have the bits we need.
                let mut builtin_handler: Builtin = builtin::NoBuiltinId;
                if IsStoreHandler((*maybe_code_handler).object().op_deref()) {
                    let data_handler = Cast_StoreHandler_Object_DirectHandle(
                        (*maybe_code_handler).object(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if IsSmi_Tagged_Object(
                        DataHandler::smi_handler(data_handler.op_arrow().op_arrow().op_arrow() as *const DataHandler)
                            .base,
                    ) {
                        // Decode the KeyedAccessStoreMode information from the Handler.
                        mode = StoreHandler::GetKeyedAccessStoreMode(Tagged_MaybeObject::new_Union_Smi_Code(
                            DataHandler::smi_handler(
                                data_handler.op_arrow().op_arrow().op_arrow() as *const DataHandler
                            ),
                        ));
                        if !StoreModeIsInBounds(mode) {
                            return mode;
                        }
                        break 'next;
                    } else {
                        let code = TrustedCast_Code_Union_Smi_Code_Tagged(
                            DataHandler::smi_handler(
                                data_handler.op_arrow().op_arrow().op_arrow() as *const DataHandler
                            ),
                            SourceLocation::CurrentIfDebug(),
                        );
                        builtin_handler = Code::builtin_id(code.op_arrow());
                    }
                } else if IsSmi_Tagged_Object((*maybe_code_handler).object().op_deref()) {
                    // Skip for Proxy Handlers.
                    if (*maybe_code_handler).object().op_deref().base.op_eq_1_usize(StoreHandler::StoreProxy().base) {
                        break 'next;
                    }
                    // Decode the KeyedAccessStoreMode information from the Handler.
                    mode = StoreHandler::GetKeyedAccessStoreMode((*maybe_code_handler).op_deref());
                    if !StoreModeIsInBounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else if IsDefineKeyedOwnICKind(Self::kind(this)) {
                    mode = StoreHandler::GetKeyedAccessStoreMode((*maybe_code_handler).op_deref());
                    if !StoreModeIsInBounds(mode) {
                        return mode;
                    }
                    break 'next;
                } else {
                    // Element store without prototype chain check.
                    let code = TrustedCast_Code_Object_Tagged(
                        (*maybe_code_handler).object().op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    builtin_handler = Code::builtin_id(code.op_arrow());
                }
                if Builtins::IsBuiltinId_Builtin(builtin_handler) {
                    if !BuiltinHasKeyedAccessStoreMode(builtin_handler) {
                        break 'next;
                    }
                    mode = KeyedAccessStoreModeForBuiltin(builtin_handler);
                    break 'outer;
                }
            }
            MapsAndHandlers_Iterator_::op_inc(&raw mut begin_1);
        }
        mode
    }

    pub unsafe fn IsOneMapManyNames(this: *const Self) -> bool {
        if !IsKeyedLoadICKind(Self::kind(this)) && !IsKeyedStoreICKind(Self::kind(this)) {
            return false;
        }
        let pair = Self::GetFeedbackPair(this);
        let mut heap_object = Tagged_HeapObject::new();
        if !pair.first.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            return false;
        }
        if !IsMap_Tagged_HeapObject(heap_object) {
            return false;
        }
        if !IsAnyWasmObjectMap(Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug())) {
            return false;
        }
        if !IsSmi_0_usize(pair.second.base) {
            return false;
        }
        let handler: Tagged_Smi = pair.second.base.ToSmi();
        handler.base.op_eq_1_usize(LoadHandler::LoadGeneric().base)
            || handler.base.op_eq_1_usize(StoreHandler::StoreGeneric().base)
    }

    pub unsafe fn GetKeyType(this: *const Self) -> IcCheckType {
        let mut pair = Self::GetFeedbackPair(this);
        let mut feedback = pair.first;
        if feedback.base.op_eq_0_usize(Self::MegamorphicSentinel(this).base) {
            return Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
                Cast_Smi_MaybeObject_Tagged(pair.second, SourceLocation::CurrentIfDebug()).base,
            ));
        }
        if Self::IsOneMapManyNames(this) {
            return ic_check_type::kProperty;
        }
        let maybe_name =
            *if IsDefineKeyedOwnPropertyInLiteralKind(Self::kind(this)) || IsDefineKeyedOwnICKind(Self::kind(this)) {
                &raw mut pair.second
            } else {
                &raw mut feedback
            };
        if IsPropertyNameFeedback(maybe_name) { ic_check_type::kProperty } else { ic_check_type::kElement }
    }

    pub unsafe fn GetBinaryOperationFeedback(this: *const Self) -> BinaryOperationHint {
        let feedback: i32 = Self::GetFeedback(this).base.ToSmi().value();
        BinaryOperationHintFromFeedback(feedback)
    }

    pub unsafe fn GetCompareOperationFeedback(this: *const Self) -> CompareOperationHint {
        let feedback: i32 = Self::GetFeedback(this).base.ToSmi().value();
        CompareOperationHintFromFeedback(feedback)
    }

    pub unsafe fn GetTypeOfFeedback(this: *const Self) -> TypeOfFeedback_Result_ {
        Self::GetFeedback(this).base.ToSmi().value() as TypeOfFeedback_Result_
    }

    pub unsafe fn GetForInFeedback(this: *const Self) -> ForInHint {
        let feedback: i32 = Self::GetFeedback(this).base.ToSmi().value();
        ForInHintFromFeedback(feedback as ForInFeedback)
    }

    pub unsafe fn GetConstructorFeedback(this: *const Self) -> MaybeDirectHandle_JSObject {
        let feedback = Self::GetFeedback(this);
        let mut heap_object = Tagged_HeapObject::new();
        if feedback.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            return MaybeDirectHandle_JSObject::new_JSObject(
                (*Self::config(this))
                    .NewHandle_JSObject(Cast_JSObject_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug())),
            );
        }
        MaybeDirectHandle_JSObject::new()
    }
}

impl FeedbackIterator {
    pub unsafe fn ctor(this: *mut Self, nexus: *const FeedbackNexus) {
        (*this).polymorphic_feedback_ = DirectHandle_WeakFixedArray::new();
        (*this).map_ = Tagged_Map::new();
        (*this).handler_ = Tagged_MaybeObject::new();
        (*this).done_ = false;
        (*this).index_ = -1;
        (*this).state_ = Self::kOther;
        let pair = FeedbackNexus::GetFeedbackPair(nexus);
        let feedback = pair.first;
        let is_named_feedback = IsPropertyNameFeedback(feedback);
        let mut heap_object = Tagged_HeapObject::new();
        if (feedback.base.GetHeapObjectIfStrong(&raw mut heap_object)
            && IsWeakFixedArray_Tagged_HeapObject(heap_object))
            || is_named_feedback
        {
            (*this).index_ = 0;
            (*this).state_ = Self::kPolymorphic;
            heap_object = feedback.base.GetHeapObjectAssumeStrong();
            if is_named_feedback {
                (*this).polymorphic_feedback_ = DirectHandle_WeakFixedArray::new_WeakFixedArray(
                    (*FeedbackNexus::config(nexus)).NewHandle_WeakFixedArray(Cast_WeakFixedArray_HeapObject_Tagged(
                        pair.second.base.GetHeapObjectAssumeStrong(),
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            } else {
                (*this).polymorphic_feedback_ = DirectHandle_WeakFixedArray::new_WeakFixedArray(
                    (*FeedbackNexus::config(nexus)).NewHandle_WeakFixedArray(Cast_WeakFixedArray_HeapObject_Tagged(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            }
            Self::AdvancePolymorphic(this);
        } else if feedback.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            (*this).state_ = Self::kMonomorphic;
            let handler = pair.second;
            (*this).map_ = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
            (*this).handler_ = handler;
        } else {
            (*this).done_ = true;
        }
    }

    pub unsafe fn Advance(this: *mut Self) {
        rt::check!(!(*this).done_, V8_Fatal, c"!done_");
        if (*this).state_ as i32 == Self::kMonomorphic as i32 {
            (*this).done_ = true;
            return;
        }
        let _cmp = base_CmpEQImpl_State_State_State_State_424_75f30((*this).state_, Self::kPolymorphic);
        rt::check!(_cmp, V8_Fatal, c"state_ == kPolymorphic");
        Self::AdvancePolymorphic(this);
    }

    pub unsafe fn AdvancePolymorphic(this: *mut Self) {
        rt::check!(!(*this).done_, V8_Fatal, c"!done_");
        let _cmp = base_CmpEQImpl_State_State_State_State_424_75f30((*this).state_, Self::kPolymorphic);
        rt::check!(_cmp, V8_Fatal, c"state_ == kPolymorphic");
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*(*this).polymorphic_feedback_.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let mut heap_object = Tagged_HeapObject::new();
        while ((*this).index_ as u32) < length {
            if TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                (*this).polymorphic_feedback_.op_arrow().op_arrow().op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                (*this).index_ as u32,
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object)
            {
                let handler = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    (*this).polymorphic_feedback_.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    (*this).index_.wrapping_add(Self::kHandlerOffset) as u32,
                );
                (*this).map_ = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                (*this).handler_ = handler;
                (*this).index_ = (*this).index_.wrapping_add(Self::kEntrySize);
                return;
            }
            (*this).index_ = (*this).index_.wrapping_add(Self::kEntrySize);
        }
        let _cmp = CmpEQImpl_i32_u32((*this).index_, length);
        rt::check!(_cmp, V8_Fatal, c"index_ == length");
        (*this).done_ = true;
    }
}

pub type UpdateFeedbackMode = i32;
pub mod update_feedback_mode {
    pub const kOptionalFeedback: i32 = 0;
    pub const kGuaranteedFeedback: i32 = 1;
    pub const kNoFeedback: i32 = 2;
}

// Which feedback slots to clear in Clear().
pub type ClearBehavior = i32;
pub mod clear_behavior {
    pub const kDefault: i32 = 0;
    pub const kClearAll: i32 = 1;
}

pub type FeedbackSlotKind = u8;
pub mod feedback_slot_kind {
    pub const kInvalid: u8 = 0;
    pub const kStoreGlobalSloppy: u8 = 1;
    pub const kSetNamedSloppy: u8 = 2;
    pub const kSetKeyedSloppy: u8 = 3;
    pub const kLastSloppyKind: u8 = kSetKeyedSloppy;
    pub const kCall: u8 = 4;
    pub const kLoadProperty: u8 = 5;
    pub const kLoadGlobalNotInsideTypeof: u8 = 6;
    pub const kLoadGlobalInsideTypeof: u8 = 7;
    pub const kLoadKeyed: u8 = 8;
    pub const kHasKeyed: u8 = 9;
    pub const kStoreGlobalStrict: u8 = 10;
    pub const kSetNamedStrict: u8 = 11;
    pub const kDefineNamedOwn: u8 = 12;
    pub const kDefineKeyedOwn: u8 = 13;
    pub const kSetKeyedStrict: u8 = 14;
    pub const kStoreInArrayLiteral: u8 = 15;
    pub const kBinaryOp: u8 = 16;
    pub const kCompareOp: u8 = 17;
    pub const kDefineKeyedOwnPropertyInLiteral: u8 = 18;
    pub const kLiteral: u8 = 19;
    pub const kForIn: u8 = 20;
    pub const kInstanceOf: u8 = 21;
    pub const kTypeOf: u8 = 22;
    pub const kCloneObject: u8 = 23;
    pub const kStringAddAndInternalize: u8 = 24;
    pub const kJumpLoop: u8 = 25;
    pub const kLast: u8 = kJumpLoop;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapsAndHandlers {
    pub maps_: MapHandles,
    pub handlers_: DirectHandleSmallVector_Object_4,
    pub handlers_reference_types_: SmallVector_HeapObjectReferenceType_4,
}

impl rt::Destroy for MapsAndHandlers {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapsAndHandlers) { MapsAndHandlers::dtor(this) }
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_HeapObjectReferenceType_4::dtor(&raw mut (*this).handlers_reference_types_);
        DirectHandleSmallVector_Object_4::dtor(&raw mut (*this).handlers_);
        MapHandles::dtor(&raw mut (*this).maps_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        MapHandles::ctor_Isolate(&raw mut (*this).maps_, isolate);
        DirectHandleSmallVector_Object_4::ctor_Isolate(&raw mut (*this).handlers_, isolate);
        SmallVector_HeapObjectReferenceType_4::ctor(&raw mut (*this).handlers_reference_types_);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { MapHandles::empty(&raw const (*this).maps_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { MapHandles::size(&raw const (*this).maps_) }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, capacity: usize) {
        MapHandles::reserve(&raw mut (*this).maps_, capacity);
        DirectHandleSmallVector_Object_4::reserve(&raw mut (*this).handlers_, capacity);
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, i: usize) -> pair_DirectHandle_Map_aa6b {
        let mut handler = MaybeObjectDirectHandle::new();
        match *SmallVector_HeapObjectReferenceType_4::op_index_const(&raw const (*this).handlers_reference_types_, i) {
            heap_object_reference_type::STRONG => {
                handler = MaybeObjectDirectHandle::new_DirectHandle_Object(
                    *DirectHandleSmallVector_Object_4::op_index_const(&raw const (*this).handlers_, i),
                );
            }
            heap_object_reference_type::WEAK => {
                handler = MaybeObjectDirectHandle::Weak(*DirectHandleSmallVector_Object_4::op_index_const(
                    &raw const (*this).handlers_,
                    i,
                ));
            }
            _ => {}
        }
        pair_DirectHandle_Map_aa6b::new_01db(*MapHandles::op_index_const(&raw const (*this).maps_, i), handler)
    }

    #[inline]
    pub unsafe fn set_map(this: *mut Self, i: usize, map: DirectHandle_Map) {
        *MapHandles::op_index(&raw mut (*this).maps_, i) = map;
    }

    #[inline]
    pub unsafe fn set_handler(this: *mut Self, i: usize, handler: MaybeObjectDirectHandle) {
        *DirectHandleSmallVector_Object_4::op_index(&raw mut (*this).handlers_, i) =
            if handler.is_null() { DirectHandle_Object::new() } else { handler.object() };
        *SmallVector_HeapObjectReferenceType_4::op_index(&raw mut (*this).handlers_reference_types_, i) =
            handler.reference_type();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapsAndHandlers_Iterator_ {
    pub container_: *const MapsAndHandlers,
    pub index_: usize,
}

impl MapsAndHandlers_Iterator_ {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).index_ != other.index_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_deref(self) -> pair_DirectHandle_Map_aa6b {
        MapsAndHandlers::op_index(self.container_, self.index_)
    }

    #[inline]
    pub unsafe fn new(container: *const MapsAndHandlers, i: usize) -> Self { Self { container_: container, index_: i } }
}

impl MapsAndHandlers {
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, map: DirectHandle_Map, handler: MaybeObjectDirectHandle) {
        MapHandles::push_back(&raw mut (*this).maps_, map);
        DirectHandleSmallVector_Object_4::push_back(
            &raw mut (*this).handlers_,
            if handler.is_null() { DirectHandle_Object::new() } else { handler.object() },
        );
        SmallVector_HeapObjectReferenceType_4::push_back(
            &raw mut (*this).handlers_reference_types_,
            handler.reference_type(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> MapsAndHandlers_Iterator_ { MapsAndHandlers_Iterator_::new(this, 0) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> MapsAndHandlers_Iterator_ {
        MapsAndHandlers_Iterator_::new(this, Self::size(this))
    }

    #[inline]
    pub unsafe fn maps(this: *mut Self) -> Vector_DirectHandle_Map { VectorOf_MapHandles_ref(&raw mut (*this).maps_) }
}

#[inline]
pub unsafe fn IsLoadICKind(kind: FeedbackSlotKind) -> bool { kind == feedback_slot_kind::kLoadProperty }

#[inline]
pub unsafe fn IsLoadGlobalICKind(kind: FeedbackSlotKind) -> bool {
    kind == feedback_slot_kind::kLoadGlobalNotInsideTypeof || kind == feedback_slot_kind::kLoadGlobalInsideTypeof
}

#[inline]
pub unsafe fn IsKeyedLoadICKind(kind: FeedbackSlotKind) -> bool { kind == feedback_slot_kind::kLoadKeyed }

#[inline]
pub unsafe fn IsKeyedHasICKind(kind: FeedbackSlotKind) -> bool { kind == feedback_slot_kind::kHasKeyed }

#[inline]
pub unsafe fn IsStoreGlobalICKind(kind: FeedbackSlotKind) -> bool {
    kind == feedback_slot_kind::kStoreGlobalSloppy || kind == feedback_slot_kind::kStoreGlobalStrict
}

#[inline]
pub unsafe fn IsDefineNamedOwnICKind(kind: FeedbackSlotKind) -> bool { kind == feedback_slot_kind::kDefineNamedOwn }

#[inline]
pub unsafe fn IsDefineKeyedOwnICKind(kind: FeedbackSlotKind) -> bool { kind == feedback_slot_kind::kDefineKeyedOwn }

#[inline]
pub unsafe fn IsDefineKeyedOwnPropertyInLiteralKind(kind: FeedbackSlotKind) -> bool {
    kind == feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral
}

#[inline]
pub unsafe fn IsKeyedStoreICKind(kind: FeedbackSlotKind) -> bool {
    kind == feedback_slot_kind::kSetKeyedSloppy || kind == feedback_slot_kind::kSetKeyedStrict
}

#[inline]
pub unsafe fn IsStoreInArrayLiteralICKind(kind: FeedbackSlotKind) -> bool {
    kind == feedback_slot_kind::kStoreInArrayLiteral
}

#[inline]
pub unsafe fn GetLanguageModeFromSlotKind(kind: FeedbackSlotKind) -> LanguageMode {
    if kind <= feedback_slot_kind::kLastSloppyKind { language_mode::kSloppy } else { language_mode::kStrict }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureFeedbackCellArray {
    pub base: TaggedArrayBase_ebc1,
    pub flexible_array_member_data_: [TaggedMember_FeedbackCell; 0],
}

impl ClosureFeedbackCellArray {
    pub const kMapRootIndex: RootIndex = root_index::kClosureFeedbackCellArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_ClosureFeedbackCellArray() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_FeedbackCell; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_FeedbackCell; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector {
    pub base: HeapObject,
    pub length_: i32,
    pub invocation_count_: atomic_i32,
    pub invocation_count_before_stable_: atomic_u8,
    pub osr_state_: FeedbackVector_OsrState,
    pub flags_: FeedbackVector_Flags,
    pub shared_function_info_: TaggedMember_SharedFunctionInfo,
    pub closure_feedback_cell_array_: TaggedMember_ClosureFeedbackCellArray,
    pub parent_feedback_cell_: TaggedMember_FeedbackCell,
    pub flexible_array_member_data_: [TaggedMember_MaybeObject; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector_OsrState {
    pub base: BitFieldGroup_OsrState_u8,
}

impl FeedbackVector_OsrState {
    #[inline]
    pub unsafe fn new_u8(p1: u8) -> Self { Self { base: BitFieldGroup_OsrState_u8::new_u8(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_OsrState_u8::new() } }

    #[inline]
    pub unsafe fn osr_urgency(self) -> u32 { self.base.get_BitField_u32_0_3_u8() }

    #[inline]
    pub unsafe fn with_osr_urgency(self, value: u32) -> Self { self.base.with_BitField_u32_0_3_u8(value) }

    #[inline]
    pub unsafe fn maybe_has_turbofan_osr_code(self) -> bool { self.base.get_BitField_bool_3_1_u8() }

    #[inline]
    pub unsafe fn with_maybe_has_turbofan_osr_code(self, value: bool) -> Self {
        self.base.with_BitField_bool_3_1_u8(value)
    }

    #[inline]
    pub unsafe fn maybe_has_maglev_osr_code(self) -> bool { self.base.get_BitField_bool_4_1_u8() }

    #[inline]
    pub unsafe fn with_maybe_has_maglev_osr_code(self, value: bool) -> Self {
        self.base.with_BitField_bool_4_1_u8(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector_Flags {
    pub base: BitFieldGroup_Flags_u16,
}

impl FeedbackVector_Flags {
    #[inline]
    pub unsafe fn new_u16(p1: u16) -> Self { Self { base: BitFieldGroup_Flags_u16::new_u16(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_Flags_u16::new() } }

    #[inline]
    pub unsafe fn tiering_in_progress(self) -> bool { self.base.get_BitField_bool_0_1_u16() }

    #[inline]
    pub unsafe fn with_tiering_in_progress(self, value: bool) -> Self { self.base.with_BitField_bool_0_1_u16(value) }

    #[inline]
    pub unsafe fn osr_tiering_in_progress(self) -> bool { self.base.get_BitField_bool_1_1_u16() }

    #[inline]
    pub unsafe fn with_osr_tiering_in_progress(self, value: bool) -> Self {
        self.base.with_BitField_bool_1_1_u16(value)
    }

    #[inline]
    pub unsafe fn interrupt_budget_reset_by_ic_change(self) -> bool { self.base.get_BitField_bool_2_1_u16() }

    #[inline]
    pub unsafe fn with_interrupt_budget_reset_by_ic_change(self, value: bool) -> Self {
        self.base.with_BitField_bool_2_1_u16(value)
    }
}

impl FeedbackVector {
    // The [osr_urgency] controls when OSR is attempted, and is incremented as
    // the function becomes hotter. When the current loop depth is less than the
    // osr_urgency, JumpLoop calls into runtime to attempt OSR optimization.
    pub const kMaxOsrUrgency: i32 = 6;

    // Conversion from a slot to an integer index to the underlying array.
    #[inline]
    pub unsafe fn GetIndex(slot: FeedbackSlot) -> i32 { slot.ToInt() }

    // Clears the vector slots. Return true if feedback has changed.
    #[inline]
    pub unsafe fn ClearSlots(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::ClearSlots_ClearBehavior(this, isolate, clear_behavior::kDefault)
    }

    // As above, but clears *all* slots - even those that we usually keep (e.g.:
    // BinaryOp feedback).
    #[inline]
    pub unsafe fn ClearAllSlotsForTesting(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::ClearSlots_ClearBehavior(this, isolate, clear_behavior::kClearAll)
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_FeedbackVector() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn raw_feedback_slots_const(this: *const Self) -> *const [TaggedMember_MaybeObject; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn raw_feedback_slots(this: *mut Self) -> *mut [TaggedMember_MaybeObject; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    pub const kHeaderSize: i32 = 28;
}

pub static FeedbackVector_kHeaderSize_: rt::Const<i32> = rt::Const::new(FeedbackVector::kHeaderSize);

impl FeedbackVector {
    pub const kRawFeedbackSlotsOffset: i32 = 28;

    pub const kMaxLength: i32 = (kMaxInt - Self::kHeaderSize) / kTaggedSize;

    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        let _cmp = CmpGEImpl_i32_i32(length, 0);
        rt::check!(_cmp, V8_Fatal, c"length >= 0");
        let _cmp = CmpLEImpl_i32_i32(length, Self::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= kMaxLength");
        Self::OffsetOfDataStart_FeedbackVector().wrapping_add(length.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        Self::OffsetOfDataStart_FeedbackVector().wrapping_add(index.wrapping_mul(kTaggedSize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorSpec {
    pub slot_kinds_: ZoneVector_FeedbackSlotKind,
    // A vector containing the parameter count for every create closure slot.
    pub create_closure_parameter_counts_: ZoneVector_u16,
}

impl FeedbackVectorSpec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).slot_kinds_ = ZoneVector_FeedbackSlotKind::new(zone);
        (*this).create_closure_parameter_counts_ = ZoneVector_u16::new(zone);
        ZoneVector_FeedbackSlotKind::reserve(&raw mut (*this).slot_kinds_, 16);
    }

    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 {
        ZoneVector_FeedbackSlotKind::size(&raw const (*this).slot_kinds_) as i32
    }

    #[inline]
    pub unsafe fn create_closure_slot_count(this: *const Self) -> i32 {
        ZoneVector_u16::size(&raw const (*this).create_closure_parameter_counts_) as i32
    }

    #[inline]
    pub unsafe fn AddCreateClosureParameterCount(this: *mut Self, parameter_count: u16) -> i32 {
        ZoneVector_u16::internal_push_back_u16_ref_b18bc(
            &raw mut (*this).create_closure_parameter_counts_,
            &raw const parameter_count,
        );
        Self::create_closure_slot_count(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn GetCreateClosureParameterCount(this: *const Self, index: i32) -> u16 {
        *ZoneVector_u16::at(&raw const (*this).create_closure_parameter_counts_, index as usize)
    }

    #[inline]
    pub unsafe fn GetKind(this: *const Self, slot: FeedbackSlot) -> FeedbackSlotKind {
        *ZoneVector_FeedbackSlotKind::at(&raw const (*this).slot_kinds_, slot.ToInt() as usize)
    }

    #[inline]
    pub unsafe fn AddCallICSlot(this: *mut Self) -> FeedbackSlot { Self::AddSlot(this, feedback_slot_kind::kCall) }

    #[inline]
    pub unsafe fn AddLoadICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kLoadProperty)
    }

    #[inline]
    pub unsafe fn AddLoadGlobalICSlot(this: *mut Self, typeof_mode: TypeofMode) -> FeedbackSlot {
        Self::AddSlot(
            this,
            if typeof_mode == typeof_mode::kInside {
                feedback_slot_kind::kLoadGlobalInsideTypeof
            } else {
                feedback_slot_kind::kLoadGlobalNotInsideTypeof
            },
        )
    }

    #[inline]
    pub unsafe fn AddKeyedLoadICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kLoadKeyed)
    }

    #[inline]
    pub unsafe fn AddKeyedHasICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kHasKeyed)
    }

    #[inline]
    pub unsafe fn GetStoreICSlot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlotKind {
        if is_strict(language_mode) { feedback_slot_kind::kSetNamedStrict } else { feedback_slot_kind::kSetNamedSloppy }
    }

    #[inline]
    pub unsafe fn AddStoreICSlot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        Self::AddSlot(this, Self::GetStoreICSlot(this, language_mode))
    }

    #[inline]
    pub unsafe fn AddDefineNamedOwnICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kDefineNamedOwn)
    }

    // Similar to DefinedNamedOwn, but will throw if a private field already
    // exists.
    #[inline]
    pub unsafe fn AddDefineKeyedOwnICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kDefineKeyedOwn)
    }

    #[inline]
    pub unsafe fn AddStoreGlobalICSlot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        Self::AddSlot(
            this,
            if is_strict(language_mode) {
                feedback_slot_kind::kStoreGlobalStrict
            } else {
                feedback_slot_kind::kStoreGlobalSloppy
            },
        )
    }

    #[inline]
    pub unsafe fn GetKeyedStoreICSlotKind(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlotKind {
        if is_strict(language_mode) { feedback_slot_kind::kSetKeyedStrict } else { feedback_slot_kind::kSetKeyedSloppy }
    }

    #[inline]
    pub unsafe fn AddKeyedStoreICSlot(this: *mut Self, language_mode: LanguageMode) -> FeedbackSlot {
        Self::AddSlot(this, Self::GetKeyedStoreICSlotKind(this, language_mode))
    }

    #[inline]
    pub unsafe fn AddStoreInArrayLiteralICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kStoreInArrayLiteral)
    }

    #[inline]
    pub unsafe fn AddBinaryOpICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kBinaryOp)
    }

    #[inline]
    pub unsafe fn AddCompareICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kCompareOp)
    }

    #[inline]
    pub unsafe fn AddForInSlot(this: *mut Self) -> FeedbackSlot { Self::AddSlot(this, feedback_slot_kind::kForIn) }

    #[inline]
    pub unsafe fn AddInstanceOfSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kInstanceOf)
    }

    #[inline]
    pub unsafe fn AddTypeOfSlot(this: *mut Self) -> FeedbackSlot { Self::AddSlot(this, feedback_slot_kind::kTypeOf) }

    #[inline]
    pub unsafe fn AddLiteralSlot(this: *mut Self) -> FeedbackSlot { Self::AddSlot(this, feedback_slot_kind::kLiteral) }

    #[inline]
    pub unsafe fn AddDefineKeyedOwnPropertyInLiteralICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kDefineKeyedOwnPropertyInLiteral)
    }

    #[inline]
    pub unsafe fn AddCloneObjectSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kCloneObject)
    }

    #[inline]
    pub unsafe fn AddJumpLoopSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kJumpLoop)
    }

    #[inline]
    pub unsafe fn AddStringAddAndInternalizeICSlot(this: *mut Self) -> FeedbackSlot {
        Self::AddSlot(this, feedback_slot_kind::kStringAddAndInternalize)
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, kind: FeedbackSlotKind) {
        ZoneVector_FeedbackSlotKind::push_back(&raw mut (*this).slot_kinds_, &raw const kind);
    }
}

// Helper class that creates a feedback slot on-demand.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFeedbackSlot {
    pub kind_: FeedbackSlotKind,
    pub slot_: FeedbackSlot,
    pub spec_: *mut FeedbackVectorSpec,
}

impl SharedFeedbackSlot {
    // FeedbackSlot default constructor constructs an invalid slot.
    #[inline]
    pub unsafe fn new(spec_: *mut FeedbackVectorSpec, kind: FeedbackSlotKind) -> Self {
        Self { kind_: kind, slot_: FeedbackSlot::new(), spec_ }
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self) -> FeedbackSlot {
        if (*this).slot_.IsInvalid() {
            (*this).slot_ = FeedbackVectorSpec::AddSlot((*this).spec_, (*this).kind_);
        }
        (*this).slot_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadata {
    pub base: HeapObject,
    pub slot_count_: i32,
    pub create_closure_slot_count_: i32,
}

impl FeedbackMetadata {
    // The number of slots that this metadata contains. Stored as an int32.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { (*this).slot_count_ }

    // The number of feedback cells required for create closures. Stored as an
    // int32.
    // TODO(mythria): Consider using 16 bits for this and slot_count so that we
    // can save 4 bytes.
    #[inline]
    pub unsafe fn create_closure_slot_count(this: *const Self) -> i32 { (*this).create_closure_slot_count_ }

    #[inline]
    pub unsafe fn SizeFor(slot_count: i32, create_closure_slot_count: i32) -> i32 {
        ((Self::kHeaderSize
            .wrapping_add(Self::word_count(slot_count).wrapping_mul(kInt32Size))
            .wrapping_add(create_closure_slot_count.wrapping_mul(kUInt16Size)) as isize)
            .wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }

    // The number of int32 data fields needed to store {slot_count} slots.
    // Does not include any extra padding for pointer size alignment.
    #[inline]
    pub unsafe fn word_count(slot_count: i32) -> i32 {
        BitSetComputer_FeedbackSlotKind_5_32_u32::word_count(slot_count)
    }

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadataIterator {
    // The reason for having a handle and a raw pointer to the meta data is
    // to have a single iterator implementation for both "handlified" and raw
    // pointer use cases.
    pub metadata_handle_: Handle_FeedbackMetadata,
    pub metadata_: Tagged_FeedbackMetadata,
    pub cur_slot_: FeedbackSlot,
    pub next_slot_: FeedbackSlot,
    pub slot_kind_: FeedbackSlotKind,
}

impl FeedbackMetadataIterator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(metadata: Handle_FeedbackMetadata) -> Self {
        Self {
            metadata_handle_: metadata,
            metadata_: Tagged_FeedbackMetadata::new(),
            cur_slot_: FeedbackSlot::new(),
            next_slot_: FeedbackSlot::new_i32(0),
            slot_kind_: feedback_slot_kind::kInvalid,
        }
    }

    #[inline]
    pub unsafe fn new_Tagged_FeedbackMetadata(
        metadata: Tagged_FeedbackMetadata,
        no_gc: DisallowGarbageCollection,
    ) -> Self {
        Self {
            metadata_handle_: Handle_FeedbackMetadata::new(),
            metadata_: metadata,
            cur_slot_: FeedbackSlot::new(),
            next_slot_: FeedbackSlot::new_i32(0),
            slot_kind_: feedback_slot_kind::kInvalid,
        }
    }

    // Returns slot kind of the last slot returned by Next().
    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).slot_kind_ }

    #[inline]
    pub unsafe fn metadata(this: *const Self) -> Tagged_FeedbackMetadata {
        if !(*this).metadata_handle_.base.is_null() { (*this).metadata_handle_.op_deref() } else { (*this).metadata_ }
    }
}

// NexusConfig adapts the FeedbackNexus to be used on the main thread
// or a background thread. It controls the actual read and writes of
// the underlying feedback vector, manages the creation of handles, and
// expresses capabilities available in the very different contexts of
// main and background thread. Here are the differences:
//
// Capability:      MainThread           BackgroundThread
// Write to vector  Allowed              Not allowed
// Handle creation  Via Isolate          Via LocalHeap
// Reads of vector  "Live"               Cached after initial read
// Thread safety    Exclusive write,     Shared read only
//                  shared read
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NexusConfig {
    pub isolate_: *mut Isolate,
    pub local_heap_: *mut LocalHeap,
}

impl NexusConfig {
    #[inline]
    pub unsafe fn FromMainThread(isolate: *mut Isolate) -> Self { Self::new(isolate) }

    #[inline]
    pub unsafe fn FromBackgroundThread(isolate: *mut Isolate, local_heap: *mut LocalHeap) -> Self {
        Self::new_LocalHeap_ptr(isolate, local_heap)
    }
}

pub type NexusConfig_Mode = u32;
impl NexusConfig {
    pub const MainThread: NexusConfig_Mode = 0;
    pub const BackgroundThread: NexusConfig_Mode = 1;

    #[inline]
    pub unsafe fn mode(self) -> NexusConfig_Mode {
        if self.local_heap_.is_null() { Self::MainThread } else { Self::BackgroundThread }
    }

    #[inline]
    pub unsafe fn isolate(self) -> *mut Isolate { self.isolate_ }

    #[inline]
    pub unsafe fn can_write(self) -> bool { self.mode() as i32 == Self::MainThread as i32 }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, local_heap_: std::ptr::null_mut::<LocalHeap>() }
    }

    #[inline]
    pub unsafe fn new_LocalHeap_ptr(isolate: *mut Isolate, local_heap: *mut LocalHeap) -> Self {
        Self { isolate_: isolate, local_heap_: local_heap }
    }
}

// A FeedbackNexus is the combination of a FeedbackVector and a slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackNexus {
    // The reason for having a vector handle and a raw pointer is that we can and
    // should use handles during IC miss, but not during GC when we clear ICs. If
    // you have a handle to the vector that is better because more operations can
    // be done, like allocation.
    pub vector_handle_: Handle_FeedbackVector,
    pub vector_: Tagged_FeedbackVector,
    pub slot_: FeedbackSlot,
    pub kind_: FeedbackSlotKind,
    // When using the background-thread configuration, a cache is used to
    // guarantee a consistent view of the feedback to FeedbackNexus methods.
    pub feedback_cache_: optional_209d,
    pub config_: NexusConfig,
}

impl FeedbackNexus {
    #[inline]
    pub unsafe fn config(this: *const Self) -> *const NexusConfig { &raw const (*this).config_ }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> Tagged_FeedbackVector {
        if (*this).vector_handle_.base.is_null() { (*this).vector_ } else { (*this).vector_handle_.op_deref() }
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> FeedbackSlot { (*this).slot_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FeedbackSlotKind { (*this).kind_ }

    #[inline]
    pub unsafe fn IsUninitialized(this: *const Self) -> bool {
        Self::ic_state(this) == inline_cache_state::UNINITIALIZED
    }

    #[inline]
    pub unsafe fn IsMegamorphic(this: *const Self) -> bool { Self::ic_state(this) == inline_cache_state::MEGAMORPHIC }

    #[inline]
    pub unsafe fn IsCleared(this: *const Self) -> bool {
        let state = Self::ic_state(this);
        !(*v8_flags.p()).use_ic.to_bool() || state == inline_cache_state::UNINITIALIZED
    }

    // For CloneObject ICs
    pub const kCloneObjectPolymorphicEntrySize: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackIterator {
    pub polymorphic_feedback_: DirectHandle_WeakFixedArray,
    pub map_: Tagged_Map,
    pub handler_: Tagged_MaybeObject,
    pub done_: bool,
    pub index_: i32,
    pub state_: FeedbackIterator_State,
}

impl FeedbackIterator {
    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool { (*this).done_ }

    #[inline]
    pub unsafe fn map(this: *mut Self) -> Tagged_Map { (*this).map_ }

    #[inline]
    pub unsafe fn handler(this: *mut Self) -> Tagged_MaybeObject { (*this).handler_ }

    pub const kEntrySize: i32 = 2;

    pub const kHandlerOffset: i32 = 1;
}

pub type FeedbackIterator_State = u32;
impl FeedbackIterator {
    pub const kMonomorphic: FeedbackIterator_State = 0;
    pub const kPolymorphic: FeedbackIterator_State = 1;
    pub const kOther: FeedbackIterator_State = 2;
}

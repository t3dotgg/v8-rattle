// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/debug-objects-inl.h, src/objects/debug-objects.cc, src/objects/debug-objects.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type, kAcquireLoad,
    kObjectAlignmentMask, kRelaxedLoad, kRelaxedStore,
};
use crate::src::copies::lib::__memory::unique_ptr::op_eq_i8_array_default_delete_i8_array;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, redirect_active_functions_mode};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::handles::handles::{
    DirectHandle_BreakPoint, DirectHandle_BreakPointInfo, DirectHandle_DebugInfo, DirectHandle_FixedArray,
    DirectHandle_Object, DirectHandle_SharedFunctionInfo, DirectHandle_StackFrameInfo,
    direct_handle_BreakPoint_Tagged_BreakPoint,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_BreakPoint;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{
    BitFieldGroup_DebuggerHints_u32, internal_BitFieldGroup_Flags_u32_080c5, internal_BitFieldGroup_Flags_u32_311c1,
};
use crate::src::objects::casting::{
    Cast_7262, Cast_BreakPointInfo_Object_Tagged, Cast_BreakPointInfo_f2d7, Cast_BreakPoint_0da2,
    Cast_BreakPoint_Object_Tagged, Cast_FixedArray_12d2, Cast_FixedArray_531f, Cast_JSAny_40ff,
    Cast_Script_HeapObject_Tagged, Cast_StackFrameInfo_Object_Tagged, Cast_d483, TrustedCast_BytecodeArray_e273,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsFixedArray, IsFixedArray_Tagged_HeapObject, IsScript_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_4e56, Tagged_BreakPoint, Tagged_ByteArray, Tagged_BytecodeArray, Tagged_FixedArray, Tagged_JSAny,
    Tagged_Object, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_StackFrameInfo, Tagged_StackTraceInfo,
    Tagged_String_, Tagged_Union_CoverageInfo_Undefined, Tagged_Union_SharedFunctionInfo_Script,
    Tagged_Union_Smi_BytecodeArray, Tagged_bf90,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember_DebuggerHints, TaggedMember_07dd, TaggedMember_923b, TaggedMember_ByteArray,
    TaggedMember_FixedArray, TaggedMember_SharedFunctionInfo, TaggedMember_Smi, TaggedMember_StackTraceInfo,
    TaggedMember_String_, TaggedMember_Union_CoverageInfo_Undefined, TaggedMember_Union_SharedFunctionInfo_Script,
    TaggedMember_c02b, internal_SmiBitFieldMember_Flags_3857d, internal_SmiBitFieldMember_Flags_c4746,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone_containers::ZoneVector_SourceRange;
use std::mem::offset_of;

impl BreakPointInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, source_position: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).break_point_info_map());
        TaggedMember_Smi::ctor(&raw mut (*this).source_position_, Smi::FromInt(source_position));
        TaggedMember_07dd::ctor_Undefined(
            &raw mut (*this).break_points_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    #[inline]
    pub unsafe fn source_position(this: *const Self) -> i32 { (*this).source_position_.load().value() }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> Tagged_bf90 { (*this).break_points_.load() }

    #[inline]
    pub unsafe fn set_break_points(this: *mut Self, value: Tagged_bf90, mode: WriteBarrierMode) {
        TaggedMember_07dd::store(&raw mut (*this).break_points_, &raw mut (*this).base.base, value, mode);
    }
}

impl BreakPoint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, id: i32, condition: Tagged_String_) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).break_point_map());
        TaggedMember_Smi::ctor(&raw mut (*this).id_, Smi::FromInt(id));
        TaggedMember_String_::ctor(&raw mut (*this).condition_, witness, condition);
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_.load().value() }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> Tagged_String_ { (*this).condition_.load() }
}

impl DebugInfo {
    #[inline]
    pub unsafe fn shared(this: *const Self) -> Tagged_SharedFunctionInfo { (*this).shared_.load() }

    #[inline]
    pub unsafe fn set_shared(this: *mut Self, value: Tagged_SharedFunctionInfo, mode: WriteBarrierMode) {
        TaggedMember_SharedFunctionInfo::store(&raw mut (*this).shared_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn debugger_hints(this: *const Self) -> DebugInfo_DebuggerHints { (*this).debugger_hints_.load() }

    #[inline]
    pub unsafe fn set_debugger_hints(this: *mut Self, value: DebugInfo_DebuggerHints) {
        SmiBitFieldMember_DebuggerHints::store(&raw mut (*this).debugger_hints_, value);
    }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> Tagged_FixedArray { (*this).break_points_.load() }

    #[inline]
    pub unsafe fn set_break_points(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).break_points_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> DebugInfo_Flags {
        internal_SmiBitFieldMember_Flags_3857d::Relaxed_Load(&raw const (*this).flags_)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: DebugInfo_Flags, p2: RelaxedStoreTag) {
        internal_SmiBitFieldMember_Flags_3857d::Relaxed_Store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn coverage_info(this: *const Self) -> Tagged_Union_CoverageInfo_Undefined {
        (*this).coverage_info_.load()
    }

    #[inline]
    pub unsafe fn set_coverage_info(
        this: *mut Self,
        value: Tagged_Union_CoverageInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_CoverageInfo_Undefined::store(
            &raw mut (*this).coverage_info_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn original_bytecode_array(this: *const Self, p1: AcquireLoadTag) -> Tagged_BytecodeArray {
        TrustedCast_BytecodeArray_e273(
            TaggedMember_923b::Acquire_Load(&raw const (*this).original_bytecode_array_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_original_bytecode_array(
        this: *mut Self,
        value: Tagged_BytecodeArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_923b::Release_Store(
            &raw mut (*this).original_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::new_BytecodeArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_original_bytecode_array(this: *mut Self) {
        TaggedMember_923b::store(
            &raw mut (*this).original_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::new_Smi(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn debug_bytecode_array(this: *const Self) -> Tagged_BytecodeArray {
        TrustedCast_BytecodeArray_e273((*this).debug_bytecode_array_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn debug_bytecode_array_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_BytecodeArray {
        TrustedCast_BytecodeArray_e273(
            TaggedMember_923b::Acquire_Load(&raw const (*this).debug_bytecode_array_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_debug_bytecode_array(
        this: *mut Self,
        value: Tagged_BytecodeArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_923b::Release_Store(
            &raw mut (*this).debug_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::new_BytecodeArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_debug_bytecode_array(this: *const Self) -> bool {
        (*this).debug_bytecode_array_.load().base.base.op_ne_1_usize(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn clear_debug_bytecode_array(this: *mut Self) {
        TaggedMember_923b::store(
            &raw mut (*this).debug_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::new_Smi(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_side_effect_state(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_BitField_i32_0_2(value));
    }

    #[inline]
    pub unsafe fn side_effect_state(this: *const Self) -> i32 { Self::debugger_hints(this).base.get_BitField_i32_0_2() }

    #[inline]
    pub unsafe fn debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.get_BitField_bool_2_1()
    }

    #[inline]
    pub unsafe fn set_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_BitField_bool_2_1(value));
    }

    #[inline]
    pub unsafe fn computed_debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.get_BitField_bool_3_1()
    }

    #[inline]
    pub unsafe fn set_computed_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn debugging_id(this: *const Self) -> i32 { Self::debugger_hints(this).base.get_BitField_i32_4_20() }

    #[inline]
    pub unsafe fn set_debugging_id(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_BitField_i32_4_20(value));
    }

    #[inline]
    pub unsafe fn HasInstrumentedBytecodeArray(this: *mut Self) -> bool { Self::has_debug_bytecode_array(this) }

    #[inline]
    pub unsafe fn OriginalBytecodeArray(this: *mut Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        Self::original_bytecode_array(this, kAcquireLoad)
    }

    #[inline]
    pub unsafe fn DebugBytecodeArray(this: *mut Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        let result = Self::debug_bytecode_array_AcquireLoadTag(this, kAcquireLoad);
        result
    }
}

impl StackFrameInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        shared_or_script: Tagged_Union_SharedFunctionInfo_Script,
        bytecode_offset_or_source_position: i32,
        function_name: Tagged_String_,
        is_constructor: bool,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).stack_frame_info_map());
        TaggedMember_Union_SharedFunctionInfo_Script::ctor(
            &raw mut (*this).shared_or_script_,
            witness,
            shared_or_script,
        );
        TaggedMember_String_::ctor(&raw mut (*this).function_name_, witness, function_name);
        internal_SmiBitFieldMember_Flags_c4746::ctor(
            &raw mut (*this).flags_,
            StackFrameInfo_Flags::new().with_is_constructor(is_constructor),
        );
        TaggedMember_Smi::ctor(
            &raw mut (*this).bytecode_offset_or_source_position_,
            Smi::FromInt(bytecode_offset_or_source_position),
        );
    }

    #[inline]
    pub unsafe fn shared_or_script(this: *const Self) -> Tagged_Union_SharedFunctionInfo_Script {
        (*this).shared_or_script_.load()
    }

    #[inline]
    pub unsafe fn set_shared_or_script(
        this: *mut Self,
        value: Tagged_Union_SharedFunctionInfo_Script,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_SharedFunctionInfo_Script::store(
            &raw mut (*this).shared_or_script_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> Tagged_String_ { (*this).function_name_.load() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> StackFrameInfo_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged_Script {
        let mut object = Self::shared_or_script(this).base;
        if IsSharedFunctionInfo_Tagged_HeapObject(object) {
            object = SharedFunctionInfo::script(Cast_d483(object, SourceLocation::CurrentIfDebug()).op_arrow());
        }
        Cast_Script_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn bytecode_offset_or_source_position(this: *const Self) -> i32 {
        (*this).bytecode_offset_or_source_position_.load().value()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_or_source_position(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).bytecode_offset_or_source_position_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { Self::flags(this).is_constructor() }
}

impl StackTraceInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, id: i32, frames: Tagged_FixedArray) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).stack_trace_info_map());
        TaggedMember_Smi::ctor(&raw mut (*this).id_, Smi::FromInt(id));
        TaggedMember_FixedArray::ctor(&raw mut (*this).frames_, witness, frames);
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_.load().value() }

    #[inline]
    pub unsafe fn frames(this: *const Self) -> Tagged_FixedArray { (*this).frames_.load() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::frames(this).op_arrow()).base.base,
        )) as i32
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_StackFrameInfo {
        Cast_StackFrameInfo_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                Self::frames(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl ErrorStackData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_data_for_call_site_infos_or_formatted_stack: Tagged_4e56,
        stack_trace: Tagged_StackTraceInfo,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).error_stack_data_map());
        TaggedMember_c02b::ctor(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack_,
            witness,
            raw_data_for_call_site_infos_or_formatted_stack,
        );
        TaggedMember_StackTraceInfo::ctor(&raw mut (*this).stack_trace_, witness, stack_trace);
    }

    #[inline]
    pub unsafe fn HasFormattedStack(this: *const Self) -> bool {
        !IsFixedArray(Self::raw_data_for_call_site_infos_or_formatted_stack(this).base)
    }

    #[inline]
    pub unsafe fn formatted_stack(this: *const Self) -> Tagged_JSAny {
        Cast_JSAny_40ff(
            TaggedMember_c02b::Relaxed_Load(&raw const (*this).raw_data_for_call_site_infos_or_formatted_stack_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_formatted_stack(this: *mut Self, value: Tagged_JSAny, mode: WriteBarrierMode) {
        TaggedMember_c02b::Relaxed_Store(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack_,
            &raw mut (*this).base.base,
            Tagged_4e56::new_JSAny(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn HasRawDataForCallSiteInfos(this: *const Self) -> bool { !Self::HasFormattedStack(this) }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_531f(
            Self::raw_data_for_call_site_infos_or_formatted_stack(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos_or_formatted_stack(this: *const Self) -> Tagged_4e56 {
        (*this).raw_data_for_call_site_infos_or_formatted_stack_.load()
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> Tagged_StackTraceInfo { (*this).stack_trace_.load() }
}

impl DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        numeric_data: Tagged_ByteArray,
        string_table: Tagged_FixedArray,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).debug_script_scope_info_map());
        TaggedMember_ByteArray::ctor(&raw mut (*this).numeric_data_, witness, numeric_data);
        TaggedMember_FixedArray::ctor(&raw mut (*this).string_table_, witness, string_table);
    }

    #[inline]
    pub unsafe fn numeric_data(this: *const Self) -> Tagged_ByteArray { (*this).numeric_data_.load() }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> Tagged_FixedArray { (*this).string_table_.load() }
}

impl CoverageInfo {
    // CoverageInfo.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { (*this).slot_count_ }

    #[inline]
    pub unsafe fn slots_start_source_position(this: *const Self, i: i32) -> i32 {
        (*(Self::slots_const(this) as *const CoverageInfoSlot).offset(i as isize)).start_source_position
    }

    #[inline]
    pub unsafe fn slots_end_source_position(this: *const Self, i: i32) -> i32 {
        (*(Self::slots_const(this) as *const CoverageInfoSlot).offset(i as isize)).end_source_position
    }

    #[inline]
    pub unsafe fn slots_block_count(this: *const Self, i: i32) -> i32 {
        (*(Self::slots_const(this) as *const CoverageInfoSlot).offset(i as isize)).block_count
    }

    #[inline]
    pub unsafe fn set_slots_block_count(this: *mut Self, i: i32, value: i32) {
        (*(Self::slots(this) as *mut CoverageInfoSlot).offset(i as isize)).block_count = value;
    }
}

impl DebugInfo {
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        Self::flags(this, kRelaxedLoad).base.to_u32() == Self::kNone && Self::debugger_hints(this).base.to_u32() == 0
    }

    pub unsafe fn HasBreakInfo(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).has_break_info() }

    pub unsafe fn DebugExecutionMode(this: *const Self) -> DebugInfo_ExecutionMode {
        if Self::flags(this, kRelaxedLoad).debug_execution_mode() { Self::kSideEffects } else { Self::kBreakpoints }
    }

    pub unsafe fn SetDebugExecutionMode(this: *mut Self, value: DebugInfo_ExecutionMode) {
        Self::set_flags(
            this,
            Self::flags(this, kRelaxedLoad).with_debug_execution_mode(value == Self::kSideEffects),
            kRelaxedStore,
        );
    }

    pub unsafe fn ClearBreakInfo(this: *mut Self, isolate: *mut Isolate) {
        if Self::HasInstrumentedBytecodeArray(this) {
            // If the function is currently running on the stack, we need to update the
            // bytecode pointers on the stack so they point to the original
            // BytecodeArray before releasing that BytecodeArray from this DebugInfo.
            // Otherwise, it could be flushed and cause problems on resume. See v8:9067.
            {
                let mut redirect_visitor = rt::room!(RedirectActiveFunctions);
                RedirectActiveFunctions::ctor(
                    &raw mut redirect_visitor,
                    isolate,
                    Self::shared(this),
                    redirect_active_functions_mode::kUseOriginalBytecode,
                );
                RedirectActiveFunctions::VisitThread(
                    &raw mut redirect_visitor,
                    isolate,
                    Isolate::thread_local_top(isolate),
                );
                ThreadManager::IterateArchivedThreads(
                    Isolate::thread_manager(isolate),
                    &raw mut redirect_visitor as *mut ThreadVisitor,
                );
            }
            SharedFunctionInfo::UninstallDebugBytecode(Self::shared(this), isolate);
        }
        Self::set_break_points(
            this,
            Tagged_FixedArray::new_ReadOnly_FixedArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array()),
            UPDATE_WRITE_BARRIER,
        );
        let new_flags: DebugInfo_Flags = Self::flags(this, kRelaxedLoad)
            .with_has_break_info(false)
            .with_prepared_for_debug_execution(false)
            .with_break_at_entry(false)
            .with_can_break_at_entry(false)
            .with_debug_execution_mode(false)
            .with_deoptimized_for_break_info(false);
        Self::set_flags(this, new_flags, kRelaxedStore);
    }

    pub unsafe fn SetBreakAtEntry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_break_at_entry(true), kRelaxedStore);
    }

    pub unsafe fn ClearBreakAtEntry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_break_at_entry(false), kRelaxedStore);
    }

    pub unsafe fn BreakAtEntry(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).break_at_entry() }

    pub unsafe fn CanBreakAtEntry(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).can_break_at_entry() }

    // Check if there is a break point at this source position.
    pub unsafe fn HasBreakPoint(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> bool {
        // Get the break point info object for this code offset.
        let break_point_info = Self::GetBreakPointInfo(this, isolate, source_position);
        // If there is no break point info object or no break points in the break
        // point info object there is no break point at this code offset.
        if IsUndefined(break_point_info) {
            return false;
        }
        BreakPointInfo::GetBreakPointCount(
            Cast_BreakPointInfo_Object_Tagged(break_point_info, SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
        ) > 0
    }

    // Get the break point info object for this source position.
    pub unsafe fn GetBreakPointInfo(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> Tagged_Object {
        let break_points_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::break_points(this).op_arrow()).base.base,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                Self::break_points(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                let break_point_info = Cast_BreakPointInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::break_points(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if BreakPointInfo::source_position(break_point_info.op_arrow()) == source_position {
                    return Tagged_Object::new_TaggedImpl_1_usize(break_point_info.base.base);
                }
            }
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
    }

    pub unsafe fn ClearBreakPoint(
        isolate: *mut Isolate,
        debug_info: DirectHandle_DebugInfo,
        break_point: DirectHandle_BreakPoint,
    ) -> bool {
        let break_points_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        for i in 0..break_points_len {
            if IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                continue;
            }
            let break_point_info = DirectHandle_BreakPointInfo::new(
                Cast_BreakPointInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if BreakPointInfo::HasBreakPoint(isolate, break_point_info, break_point) {
                BreakPointInfo::ClearBreakPoint(isolate, break_point_info, break_point);
                return true;
            }
        }
        false
    }

    pub unsafe fn SetBreakPoint(
        isolate: *mut Isolate,
        debug_info: DirectHandle_DebugInfo,
        source_position: i32,
        break_point: DirectHandle_BreakPoint,
    ) {
        let break_point_info = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Self::GetBreakPointInfo(debug_info.op_arrow().op_arrow().op_arrow(), isolate, source_position),
            isolate,
        );
        if !IsUndefined(break_point_info.op_deref()) {
            BreakPointInfo::SetBreakPoint(
                isolate,
                Cast_BreakPointInfo_f2d7(break_point_info, SourceLocation::CurrentIfDebug()),
                break_point,
            );
            return;
        }
        // Adding a new break point for a code offset which did not have any
        // break points before. Try to find a free slot.
        let mut index = optional_u32::new();
        let break_points_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        let mut i: u32 = 0;
        while i < break_points_len {
            if IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                index = optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !index.to_bool() {
            // No free slot - extend break point info array.
            let old_break_points = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let new_break_points = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                break_points_len.wrapping_add(Self::kEstimatedNofBreakPointsInFunction as u32),
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            Self::set_break_points(
                debug_info.op_arrow().op_arrow().op_arrow(),
                new_break_points.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            for i in 0..break_points_len {
                TaggedArrayBase_FixedArray_Object::set(
                    new_break_points.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    TaggedArrayBase_FixedArray_Object::get(
                        old_break_points.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            index = optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(break_points_len);
        }
        // Allocate new BreakPointInfo object and set the break point.
        let new_break_point_info = Factory::NewBreakPointInfo(Isolate::factory(isolate), source_position);
        BreakPointInfo::SetBreakPoint(isolate, new_break_point_info, break_point);
        TaggedArrayBase_FixedArray_Object::set(
            Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
            Tagged_Object::new_TaggedImpl_1_usize(new_break_point_info.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    // Get the break point objects for a source position.
    pub unsafe fn GetBreakPoints(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> DirectHandle_Object {
        let break_point_info = Self::GetBreakPointInfo(this, isolate, source_position);
        if IsUndefined(break_point_info) {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                BreakPointInfo::break_points(
                    Cast_BreakPointInfo_Object_Tagged(break_point_info, SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .base
                .base,
            ),
            isolate,
        )
    }

    // Get the total number of break points.
    pub unsafe fn GetBreakPointCount(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let mut count: u32 = 0;
        let break_points_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::break_points(this).op_arrow()).base.base,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                Self::break_points(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                let break_point_info = Cast_BreakPointInfo_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::break_points(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                count = count.wrapping_add(BreakPointInfo::GetBreakPointCount(break_point_info.op_arrow(), isolate));
            }
        }
        count
    }

    pub unsafe fn FindBreakPointInfo(
        isolate: *mut Isolate,
        debug_info: DirectHandle_DebugInfo,
        break_point: DirectHandle_BreakPoint,
    ) -> DirectHandle_Object {
        let break_points_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            )) {
                let break_point_info = DirectHandle_BreakPointInfo::new(
                    Cast_BreakPointInfo_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            Self::break_points(debug_info.op_arrow().op_arrow().op_arrow()).op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                if BreakPointInfo::HasBreakPoint(isolate, break_point_info, break_point) {
                    return DirectHandle_Object::new_BreakPointInfo(break_point_info);
                }
            }
        }
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn HasCoverageInfo(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).has_coverage_info() }

    pub unsafe fn ClearCoverageInfo(this: *mut Self, isolate: *mut Isolate) {
        if Self::HasCoverageInfo(this) {
            Self::set_coverage_info(
                this,
                Tagged_Union_CoverageInfo_Undefined::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            let new_flags: DebugInfo_Flags = Self::flags(this, kRelaxedLoad).with_has_coverage_info(false);
            Self::set_flags(this, new_flags, kRelaxedStore);
        }
    }

    pub unsafe fn GetSideEffectState(this: *mut Self, isolate: *mut Isolate) -> DebugInfo_SideEffectState {
        if Self::side_effect_state(this) == Self::kNotComputed as i32 {
            let has_no_side_effect = DebugEvaluate::FunctionGetSideEffectState(
                isolate,
                direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(Self::shared(this), isolate),
            );
            Self::set_side_effect_state(this, has_no_side_effect as i32);
        }
        Self::side_effect_state(this) as DebugInfo_SideEffectState
    }
}

pub unsafe fn IsEqual(break_point1: Tagged_BreakPoint, break_point2: Tagged_BreakPoint) -> bool {
    BreakPoint::id(break_point1.op_arrow()) == BreakPoint::id(break_point2.op_arrow())
}

impl BreakPointInfo {
    // Remove the specified break point object.
    pub unsafe fn ClearBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle_BreakPointInfo,
        break_point: DirectHandle_BreakPoint,
    ) {
        // If there are no break points just ignore.
        if IsUndefined_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            return;
        }
        // If there is a single break point clear it if it is the same.
        if !IsFixedArray_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            if IsEqual(
                Cast_BreakPoint_0da2(
                    Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            ) {
                Self::set_break_points(
                    break_point_info.op_arrow().op_arrow().op_arrow(),
                    Tagged_bf90::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
                    UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        let old_array = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_12d2(
                Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let old_array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*old_array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            old_array_len.wrapping_sub(1),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut found_count: u32 = 0;
        for i in 0..old_array_len {
            if IsEqual(
                Cast_BreakPoint_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        old_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            ) {
                found_count = found_count.wrapping_add(1);
            } else {
                TaggedArrayBase_FixedArray_Object::set(
                    new_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i.wrapping_sub(found_count),
                    TaggedArrayBase_FixedArray_Object::get(
                        old_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
        }
        // If the break point was found in the list change it.
        if found_count > 0 {
            Self::set_break_points(
                break_point_info.op_arrow().op_arrow().op_arrow(),
                Tagged_bf90::new_FixedArray(new_array.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    // Add the specified break point object.
    pub unsafe fn SetBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle_BreakPointInfo,
        break_point: DirectHandle_BreakPoint,
    ) {
        // If there was no break point objects before just set it.
        if IsUndefined_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            Self::set_break_points(
                break_point_info.op_arrow().op_arrow().op_arrow(),
                Tagged_bf90::new_BreakPoint(break_point.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was one break point object before replace with array.
        if !IsFixedArray_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            if IsEqual(
                Cast_BreakPoint_0da2(
                    Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            ) {
                return;
            }
            let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                2,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                1,
                Tagged_Object::new_TaggedImpl_1_usize(break_point.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            Self::set_break_points(
                break_point_info.op_arrow().op_arrow().op_arrow(),
                Tagged_bf90::new_FixedArray(array.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was more than one break point before extend array.
        let old_array = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_12d2(
                Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let old_array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*old_array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            old_array_len.wrapping_add(1),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for i in 0..old_array_len {
            // If the break point was there before just ignore.
            if IsEqual(
                Cast_BreakPoint_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        old_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            ) {
                return;
            }
            TaggedArrayBase_FixedArray_Object::set(
                new_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                TaggedArrayBase_FixedArray_Object::get(
                    old_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        // Add the new break point.
        TaggedArrayBase_FixedArray_Object::set(
            new_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            old_array_len,
            Tagged_Object::new_TaggedImpl_1_usize(break_point.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        Self::set_break_points(
            break_point_info.op_arrow().op_arrow().op_arrow(),
            Tagged_bf90::new_FixedArray(new_array.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn HasBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle_BreakPointInfo,
        break_point: DirectHandle_BreakPoint,
    ) -> bool {
        // No break point.
        if IsUndefined_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            return false;
        }
        // Single break point.
        if !IsFixedArray_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            return IsEqual(
                Cast_BreakPoint_0da2(
                    Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            );
        }
        // Multiple break points.
        let array = Cast_FixedArray_12d2(
            Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow()).base.base,
        ));
        for i in 0..array_len {
            if IsEqual(
                Cast_BreakPoint_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.op_deref(),
            ) {
                return true;
            }
        }
        false
    }

    pub unsafe fn GetBreakPointById(
        isolate: *mut Isolate,
        break_point_info: DirectHandle_BreakPointInfo,
        breakpoint_id: i32,
    ) -> MaybeDirectHandle_BreakPoint {
        // No break point.
        if IsUndefined_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            return MaybeDirectHandle_BreakPoint::new();
        }
        // Single break point.
        if !IsFixedArray_Tagged_HeapObject(Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()).base) {
            let breakpoint = Cast_BreakPoint_0da2(
                Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if BreakPoint::id(breakpoint.op_arrow()) == breakpoint_id {
                return MaybeDirectHandle_BreakPoint::new_BreakPoint(direct_handle_BreakPoint_Tagged_BreakPoint(
                    breakpoint, isolate,
                ));
            }
        } else {
            // Multiple break points.
            let array = Cast_FixedArray_12d2(
                Self::break_points(break_point_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*array.op_arrow()).base.base,
            ));
            for i in 0..array_len {
                let breakpoint = Cast_BreakPoint_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if BreakPoint::id(breakpoint.op_arrow()) == breakpoint_id {
                    return MaybeDirectHandle_BreakPoint::new_BreakPoint(direct_handle_BreakPoint_Tagged_BreakPoint(
                        breakpoint, isolate,
                    ));
                }
            }
        }
        MaybeDirectHandle_BreakPoint::new()
    }

    // Get the number of break points.
    pub unsafe fn GetBreakPointCount(this: *mut Self, isolate: *mut Isolate) -> u32 {
        // No break point.
        if IsUndefined_Tagged_HeapObject(Self::break_points(this).base) {
            return 0;
        }
        // Single break point.
        if !IsFixedArray_Tagged_HeapObject(Self::break_points(this).base) {
            return 1;
        }
        // Multiple break points.
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Cast_FixedArray_12d2(Self::break_points(this), SourceLocation::CurrentIfDebug()).op_arrow())
                .base
                .base,
        ))
    }
}

impl CoverageInfo {
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, slots: *const ZoneVector_SourceRange) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).coverage_info_map());
        (*this).slot_count_ = ZoneVector_SourceRange::size(slots) as i32;
        for i in 0..(*this).slot_count_ {
            let range = *ZoneVector_SourceRange::op_index_const(slots, i as usize);
            rt::new_at(
                (Self::slots(this) as *mut CoverageInfoSlot).offset(i as isize),
                CoverageInfoSlot {
                    start_source_position: range.start,
                    end_source_position: range.end,
                    block_count: 0,
                    padding: 0,
                },
            );
        }
    }

    pub unsafe fn ResetBlockCount(this: *mut Self, slot_index: i32) {
        Self::set_slots_block_count(this, slot_index, 0);
    }

    pub unsafe fn CoverageInfoPrint(this: *mut Self, os: *mut ostream, mut function_name: unique_ptr_i8_array) {
        let _function_name = rt::guard(&raw mut function_name);
        op_shl_char_traits_i8_i8_ptr(os, c"Coverage info (".as_ptr());
        if op_eq_i8_array_default_delete_i8_array(function_name, std::ptr::null_mut::<rt::c_void>()) {
            op_shl_char_traits_i8_i8_ptr(os, c"{unknown}".as_ptr());
        } else if rt::strlen(function_name.get()) > 0 {
            op_shl_char_traits_i8_i8_ptr(os, function_name.get());
        } else {
            op_shl_char_traits_i8_i8_ptr(os, c"{anonymous}".as_ptr());
        }
        ostream::__Cr_op_shl_fn_54236(op_shl_char_traits_i8_i8_ptr(os, c"):".as_ptr()), Some(endl_i8_char_traits_i8));
        let mut i: i32 = 0;
        while i < Self::slot_count(this) {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr()),
                                Self::slots_start_source_position(this, i),
                            ),
                            c",".as_ptr(),
                        ),
                        Self::slots_end_source_position(this, i),
                    ),
                    c"}".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl StackFrameInfo {
    // static
    pub unsafe fn GetSourcePosition(info: DirectHandle_StackFrameInfo) -> i32 {
        if IsScript_Tagged_HeapObject(Self::shared_or_script(info.op_arrow().op_arrow().op_arrow()).base) {
            return Self::bytecode_offset_or_source_position(info.op_arrow().op_arrow().op_arrow());
        }
        let isolate = Isolate::Current();
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Cast_7262(Self::shared_or_script(info.op_arrow().op_arrow().op_arrow()), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared);
        let source_position = AbstractCode::SourcePosition(
            SharedFunctionInfo::abstract_code(shared.op_arrow().op_arrow().op_arrow(), isolate).op_arrow(),
            isolate,
            Self::bytecode_offset_or_source_position(info.op_arrow().op_arrow().op_arrow()),
        );
        Self::set_shared_or_script(
            info.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_SharedFunctionInfo_Script::new_Script(Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_bytecode_offset_or_source_position(info.op_arrow().op_arrow().op_arrow(), source_position);
        source_position
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo {
    pub base: ExposedTrustedObject,
    pub shared_: TaggedMember_SharedFunctionInfo,
    pub debugger_hints_: SmiBitFieldMember_DebuggerHints,
    pub break_points_: TaggedMember_FixedArray,
    pub flags_: internal_SmiBitFieldMember_Flags_3857d,
    pub coverage_info_: TaggedMember_Union_CoverageInfo_Undefined,
    pub original_bytecode_array_: TaggedMember_923b,
    pub debug_bytecode_array_: TaggedMember_923b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_311c1,
}

impl DebugInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_311c1::new(p1) } }

    #[inline]
    pub unsafe fn has_break_info(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn with_has_break_info(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn prepared_for_debug_execution(self) -> bool { self.base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn with_prepared_for_debug_execution(self, value: bool) -> Self {
        self.base.with_BitField_bool_1_1(value)
    }

    #[inline]
    pub unsafe fn has_coverage_info(self) -> bool { self.base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn with_has_coverage_info(self, value: bool) -> Self { self.base.with_BitField_bool_2_1(value) }

    #[inline]
    pub unsafe fn break_at_entry(self) -> bool { self.base.get_BitField_bool_3_1() }

    #[inline]
    pub unsafe fn with_break_at_entry(self, value: bool) -> Self { self.base.with_BitField_bool_3_1(value) }

    #[inline]
    pub unsafe fn can_break_at_entry(self) -> bool { self.base.get_BitField_bool_4_1() }

    #[inline]
    pub unsafe fn with_can_break_at_entry(self, value: bool) -> Self { self.base.with_BitField_bool_4_1(value) }

    #[inline]
    pub unsafe fn debug_execution_mode(self) -> bool { self.base.get_BitField_bool_5_1() }

    #[inline]
    pub unsafe fn with_debug_execution_mode(self, value: bool) -> Self { self.base.with_BitField_bool_5_1(value) }

    #[inline]
    pub unsafe fn deoptimized_for_break_info(self) -> bool { self.base.get_BitField_bool_6_1() }

    #[inline]
    pub unsafe fn with_deoptimized_for_break_info(self, value: bool) -> Self { self.base.with_BitField_bool_6_1(value) }
}

pub type DebugInfo_Flag = u32;
impl DebugInfo {
    pub const kNone: DebugInfo_Flag = 0;
    pub const kHasBreakInfo: DebugInfo_Flag = BitField_bool_0_1::kMask;
    pub const kPreparedForDebugExecution: DebugInfo_Flag = BitField_bool_1_1::kMask;
    pub const kHasCoverageInfo: DebugInfo_Flag = BitField_bool_2_1::kMask;
    pub const kBreakAtEntry: DebugInfo_Flag = BitField_bool_3_1::kMask;
    pub const kCanBreakAtEntry: DebugInfo_Flag = BitField_bool_4_1::kMask;
    pub const kDebugExecutionMode: DebugInfo_Flag = BitField_bool_5_1::kMask;
    pub const kDeoptimizedForBreakInfo: DebugInfo_Flag = BitField_bool_6_1::kMask;
}

pub type DebugInfo_ExecutionMode = u8;
impl DebugInfo {
    pub const kBreakpoints: DebugInfo_ExecutionMode = 0;
    pub const kSideEffects: DebugInfo_ExecutionMode = DebugInfo::kDebugExecutionMode as u8;
}

pub type DebugInfo_SideEffectState = u32;
impl DebugInfo {
    pub const kNotComputed: DebugInfo_SideEffectState = 0;
    pub const kHasSideEffects: DebugInfo_SideEffectState = 1;
    pub const kRequiresRuntimeChecks: DebugInfo_SideEffectState = 2;
    pub const kHasNoSideEffect: DebugInfo_SideEffectState = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo_DebuggerHints {
    pub base: BitFieldGroup_DebuggerHints_u32,
}

impl DebugInfo_DebuggerHints {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup_DebuggerHints_u32::new(p1) } }
}

impl DebugInfo {
    pub const kNoDebuggingId: i32 = 0;

    pub const kEstimatedNofBreakPointsInFunction: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointInfo {
    pub base: Struct,
    pub source_position_: TaggedMember_Smi,
    pub break_points_: TaggedMember_07dd,
}

// Layout of a single slot within CoverageInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfoSlot {
    pub start_source_position: i32,
    pub end_source_position: i32,
    pub block_count: i32,
    pub padding: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfo {
    pub base: HeapObject,
    pub slot_count_: i32,
    pub flexible_array_member_data_: [CoverageInfoSlot; 0],
}

impl CoverageInfo {
    #[inline]
    pub unsafe fn OffsetOfDataStart_CoverageInfo() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn slots_const(this: *const Self) -> *const [CoverageInfoSlot; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn slots(this: *mut Self) -> *mut [CoverageInfoSlot; 0] { &raw mut (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn SizeFor(slot_count: i32) -> i32 {
        Self::OffsetOfDataStart_CoverageInfo()
            .wrapping_add(slot_count.wrapping_mul(size_of::<CoverageInfoSlot>() as i32))
            .wrapping_add(kObjectAlignmentMask as i32)
            & !kObjectAlignmentMask as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPoint {
    pub base: Struct,
    pub id_: TaggedMember_Smi,
    pub condition_: TaggedMember_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo {
    pub base: Struct,
    pub shared_or_script_: TaggedMember_Union_SharedFunctionInfo_Script,
    pub function_name_: TaggedMember_String_,
    pub flags_: internal_SmiBitFieldMember_Flags_c4746,
    pub bytecode_offset_or_source_position_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_080c5,
}

impl StackFrameInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_080c5::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_080c5::new() } }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn with_is_constructor(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceInfo {
    pub base: Struct,
    pub id_: TaggedMember_Smi,
    pub frames_: TaggedMember_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorStackData {
    pub base: Struct,
    pub raw_data_for_call_site_infos_or_formatted_stack_: TaggedMember_c02b,
    pub stack_trace_: TaggedMember_StackTraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScopeInfo {
    pub base: Struct,
    pub numeric_data_: TaggedMember_ByteArray,
    pub string_table_: TaggedMember_FixedArray,
}

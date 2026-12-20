// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/debug-objects-inl.h, src/objects/debug-objects.cc, src/objects/debug-objects.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_i32_0_2, BitField_i32_4_20, base_kShift_148a0, base_kShift_185f4, base_kShift_1b599,
    base_kShift_26d4c, base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type, kAcquireLoad,
    kObjectAlignmentMask, kRelaxedLoad, kRelaxedStore,
};
use crate::src::copies::lib::__memory::unique_ptr::op_eq_i8_array_default_delete_i8_array;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, redirect_active_functions_mode};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_9973d, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_44d53,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsFixedArray, IsFixedArray_Tagged_HeapObject, IsScript_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_Object, Tagged_Union_CoverageInfo_Undefined, Tagged_Union_SharedFunctionInfo_Script,
    Tagged_Union_Smi_BytecodeArray, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember, TaggedMember_923b, TaggedMember_Union_CoverageInfo_Undefined,
    TaggedMember_Union_SharedFunctionInfo_Script,
};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{
    JSAny, Union_FixedArray_BreakPoint_Undefined, Union_Smi_FixedArray_bcbc, internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::wasm::wasm_limits::kV8MaxWasmModuleSize;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl BreakPointInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, source_position: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).break_point_info_map());
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).source_position_,
            Smi::FromInt(source_position),
        );
        <TaggedMember<Union_FixedArray_BreakPoint_Undefined>>::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).break_points_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    /// Accessors
    #[inline]
    pub unsafe fn source_position(this: *const Self) -> i32 {
        (*this).source_position_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined> {
        (*this).break_points_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_break_points(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_FixedArray_BreakPoint_Undefined>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).break_points_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl BreakPoint {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        id: i32,
        condition: internal_Tagged_c3d49<String_>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).break_point_map());
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).id_, Smi::FromInt(id));
        <TaggedMember<String_>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).condition_,
            witness,
            condition,
        );
    }

    /// Accessors
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).condition_.internal_load_const_2c95f()
    }
}

impl DebugInfo {
    #[inline]
    pub unsafe fn shared(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        (*this).shared_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_shared(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<SharedFunctionInfo>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).shared_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn debugger_hints(this: *const Self) -> DebugInfo_DebuggerHints {
        (*this).debugger_hints_.internal_load_const_1cfe8()
    }

    #[inline]
    pub unsafe fn set_debugger_hints(this: *mut Self, value: DebugInfo_DebuggerHints) {
        SmiBitFieldMember::<DebugInfo_DebuggerHints>::store_DebuggerHints(&raw mut (*this).debugger_hints_, value);
    }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).break_points_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_break_points(this: *mut Self, value: internal_Tagged_c3d49<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).break_points_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> DebugInfo_Flags {
        SmiBitFieldMember::<DebugInfo_Flags>::internal_Relaxed_Load_const_fb775(&raw const (*this).flags_)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: DebugInfo_Flags, p2: RelaxedStoreTag) {
        SmiBitFieldMember::<DebugInfo_Flags>::internal_Relaxed_Store_Flags_2a399(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn coverage_info(this: *const Self) -> Tagged_Union_CoverageInfo_Undefined {
        (*this).coverage_info_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_coverage_info(
        this: *mut Self,
        value: Tagged_Union_CoverageInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_CoverageInfo_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).coverage_info_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn original_bytecode_array(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<BytecodeArray> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<BytecodeArray, BytecodeArray>(
            TaggedMember_923b::internal_Acquire_Load_const_25723(&raw const (*this).original_bytecode_array_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_original_bytecode_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_923b::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_ba59f(
            &raw mut (*this).original_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::internal_new_T_674_97d97::<BytecodeArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_original_bytecode_array(this: *mut Self) {
        TaggedMember_923b::store_Tagged_Union_Smi_BytecodeArray(
            &raw mut (*this).original_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn debug_bytecode_array(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<BytecodeArray, BytecodeArray>(
            (*this).debug_bytecode_array_.internal_load_const_323bb(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn debug_bytecode_array_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<BytecodeArray> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<BytecodeArray, BytecodeArray>(
            TaggedMember_923b::internal_Acquire_Load_const_25723(&raw const (*this).debug_bytecode_array_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_debug_bytecode_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_923b::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_ba59f(
            &raw mut (*this).debug_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::internal_new_T_674_97d97::<BytecodeArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_debug_bytecode_array(this: *const Self) -> bool {
        (*this).debug_bytecode_array_.internal_load_const_323bb().base.base.op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn clear_debug_bytecode_array(this: *mut Self) {
        TaggedMember_923b::store_Tagged_Union_Smi_BytecodeArray(
            &raw mut (*this).debug_bytecode_array_,
            &raw mut (*this).base.base.base,
            Tagged_Union_Smi_BytecodeArray::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_side_effect_state(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.internal_with_i32_const_70_ef1f9::<0, 2, { BitField_i32_0_2::base_kMask_30f76 }, { BitField_i32_0_2::base_kMax_6f39f }, { base_kShift_185f4 }>(value));
    }

    /// Indicates the side effect state.
    #[inline]
    pub unsafe fn side_effect_state(this: *const Self) -> i32 {
        Self::debugger_hints(this)
            .base
            .internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_30f76 }, { base_kShift_185f4 }>()
    }

    // --- Debugger hint flags ---
    // ---------------------------

    /// Indicates that the function should be skipped during stepping.
    #[inline]
    pub unsafe fn debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn set_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(
            this,
            Self::debugger_hints(this)
                .base
                .internal_with_bool_const_70_47cf7::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    /// Indicates that |debug_is_blackboxed| has been computed and set.
    #[inline]
    pub unsafe fn computed_debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn set_computed_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(
            this,
            Self::debugger_hints(this)
                .base
                .internal_with_bool_const_70_47cf7::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    /// Id assigned to the function for debugging.
    /// This could also be implemented as a weak hash table.
    #[inline]
    pub unsafe fn debugging_id(this: *const Self) -> i32 {
        Self::debugger_hints(this)
            .base
            .internal_get_const_64_83e79::<4, 20, { BitField_i32_4_20::base_kMask_f492f }, { base_kShift_148a0 }>()
    }

    #[inline]
    pub unsafe fn set_debugging_id(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.internal_with_i32_const_70_ef1f9::<4, 20, { BitField_i32_4_20::base_kMask_f492f }, { BitField_i32_4_20::base_kMax_753e4 }, { base_kShift_148a0 }>(value));
    }

    /// Specifies whether the associated function has an instrumented bytecode
    /// array. If so, OriginalBytecodeArray returns the non-instrumented bytecode,
    /// and DebugBytecodeArray returns the instrumented bytecode.
    #[inline]
    pub unsafe fn HasInstrumentedBytecodeArray(this: *mut Self) -> bool { Self::has_debug_bytecode_array(this) }

    #[inline]
    pub unsafe fn OriginalBytecodeArray(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray> {
        Self::original_bytecode_array(this, kAcquireLoad)
    }

    #[inline]
    pub unsafe fn DebugBytecodeArray(this: *mut Self, isolate: *mut Isolate) -> internal_Tagged_c3d49<BytecodeArray> {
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
        function_name: internal_Tagged_c3d49<String_>,
        is_constructor: bool,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).stack_frame_info_map());
        TaggedMember_Union_SharedFunctionInfo_Script::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).shared_or_script_,
            witness,
            shared_or_script,
        );
        <TaggedMember<String_>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).function_name_,
            witness,
            function_name,
        );
        SmiBitFieldMember::<StackFrameInfo_Flags>::internal_ctor_Flags_f0523(
            &raw mut (*this).flags_,
            StackFrameInfo_Flags::new().with_is_constructor(is_constructor),
        );
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).bytecode_offset_or_source_position_,
            Smi::FromInt(bytecode_offset_or_source_position),
        );
    }

    #[inline]
    pub unsafe fn shared_or_script(this: *const Self) -> Tagged_Union_SharedFunctionInfo_Script {
        (*this).shared_or_script_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_shared_or_script(
        this: *mut Self,
        value: Tagged_Union_SharedFunctionInfo_Script,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_SharedFunctionInfo_Script::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).shared_or_script_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).function_name_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> StackFrameInfo_Flags { (*this).flags_.internal_load_const_60e3b() }

    /// The script for the stack frame.
    #[inline]
    pub unsafe fn script(this: *const Self) -> internal_Tagged_c3d49<Script> {
        let mut object = Self::shared_or_script(this).base;
        if IsSharedFunctionInfo_Tagged_HeapObject(object) {
            object = SharedFunctionInfo::script(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(object, SourceLocation::CurrentIfDebug())
    }

    /// The bytecode offset or source position for the stack frame.
    #[inline]
    pub unsafe fn bytecode_offset_or_source_position(this: *const Self) -> i32 {
        (*this).bytecode_offset_or_source_position_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_or_source_position(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).bytecode_offset_or_source_position_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Indicates that the frame corresponds to a 'new' invocation.
    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { Self::flags(this).is_constructor() }
}

impl StackTraceInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        id: i32,
        frames: internal_Tagged_c3d49<FixedArray>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).stack_trace_info_map());
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).id_, Smi::FromInt(id));
        <TaggedMember<FixedArray>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).frames_,
            witness,
            frames,
        );
    }

    /// Accessors
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn frames(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).frames_.internal_load_const_2c95f()
    }

    /// Access to the stack frames.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::frames(this).op_arrow() as *const FixedArrayBase,
        )) as i32
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> internal_Tagged_c3d49<StackFrameInfo> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<StackFrameInfo>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::frames(this).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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
        raw_data_for_call_site_infos_or_formatted_stack: internal_Tagged_351e1<
            Union_Smi_FixedArray_bcbc,
            Tagged_Object,
        >,
        stack_trace: internal_Tagged_c3d49<StackTraceInfo>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).error_stack_data_map());
        <TaggedMember<Union_Smi_FixedArray_bcbc>>::internal_ctor_AllocationWitness_ref_T_f6ca3(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack_,
            witness,
            raw_data_for_call_site_infos_or_formatted_stack,
        );
        <TaggedMember<StackTraceInfo>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).stack_trace_,
            witness,
            stack_trace,
        );
    }

    #[inline]
    pub unsafe fn HasFormattedStack(this: *const Self) -> bool {
        !IsFixedArray(Self::raw_data_for_call_site_infos_or_formatted_stack(this).base)
    }

    #[inline]
    pub unsafe fn formatted_stack(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        internal_Cast_T_SourceLocation_520_9973d::<Union_Smi_FixedArray_bcbc, JSAny>(
            <TaggedMember<Union_Smi_FixedArray_bcbc>>::internal_Relaxed_Load_const_9bd37(
                &raw const (*this).raw_data_for_call_site_infos_or_formatted_stack_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_formatted_stack(
        this: *mut Self,
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_FixedArray_bcbc>>::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack_,
            &raw mut (*this).base.base,
            internal_Tagged_351e1::<Union_Smi_FixedArray_bcbc, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn HasRawDataForCallSiteInfos(this: *const Self) -> bool { !Self::HasFormattedStack(this) }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_FixedArray_bcbc, FixedArray>(
            Self::raw_data_for_call_site_infos_or_formatted_stack(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos_or_formatted_stack(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Smi_FixedArray_bcbc, Tagged_Object> {
        (*this).raw_data_for_call_site_infos_or_formatted_stack_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> internal_Tagged_c3d49<StackTraceInfo> {
        (*this).stack_trace_.internal_load_const_2c95f()
    }
}

impl DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        numeric_data: internal_Tagged_c3d49<ByteArray>,
        string_table: internal_Tagged_c3d49<FixedArray>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).debug_script_scope_info_map());
        <TaggedMember<ByteArray>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).numeric_data_,
            witness,
            numeric_data,
        );
        <TaggedMember<FixedArray>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).string_table_,
            witness,
            string_table,
        );
    }

    #[inline]
    pub unsafe fn numeric_data(this: *const Self) -> internal_Tagged_c3d49<ByteArray> {
        (*this).numeric_data_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).string_table_.internal_load_const_2c95f()
    }
}

impl CoverageInfo {
    /// CoverageInfo.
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
    /// DebugInfo can be detached from the SharedFunctionInfo iff it is empty.
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        Self::flags(this, kRelaxedLoad).base.to_u32() == Self::kNone && Self::debugger_hints(this).base.to_u32() == 0
    }

    // --- Break points ---
    // --------------------

    pub unsafe fn HasBreakInfo(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).has_break_info() }

    /// Returns current debug execution mode. Debug execution mode defines by
    /// applied to bytecode patching. False for breakpoints, true for side effect
    /// checks.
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
                rt::local!(redirect_visitor, RedirectActiveFunctions);
                RedirectActiveFunctions::ctor(
                    redirect_visitor,
                    isolate,
                    Self::shared(this),
                    redirect_active_functions_mode::kUseOriginalBytecode,
                );
                RedirectActiveFunctions::VisitThread(redirect_visitor, isolate, Isolate::thread_local_top(isolate));
                ThreadManager::IterateArchivedThreads(
                    Isolate::thread_manager(isolate),
                    redirect_visitor as *mut ThreadVisitor,
                );
            }
            SharedFunctionInfo::UninstallDebugBytecode(Self::shared(this), isolate);
        }
        Self::set_break_points(
            this,
            <internal_Tagged_c3d49<FixedArray>>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let new_flags = Self::flags(this, kRelaxedLoad)
            .with_has_break_info(false)
            .with_prepared_for_debug_execution(false)
            .with_break_at_entry(false)
            .with_can_break_at_entry(false)
            .with_debug_execution_mode(false)
            .with_deoptimized_for_break_info(false);
        Self::set_flags(this, new_flags, kRelaxedStore);
    }

    /// Accessors to flag whether to break before entering the function.
    /// This is used to break for functions with no source, e.g. builtins.
    pub unsafe fn SetBreakAtEntry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_break_at_entry(true), kRelaxedStore);
    }

    pub unsafe fn ClearBreakAtEntry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_break_at_entry(false), kRelaxedStore);
    }

    pub unsafe fn BreakAtEntry(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).break_at_entry() }

    /// Returns whether we should be able to break before entering the function.
    /// This is true for functions with no source, e.g. builtins.
    pub unsafe fn CanBreakAtEntry(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).can_break_at_entry() }

    /// Check if there is a break point at a source position.
    /// Check if there is a break point at this source position.
    pub unsafe fn HasBreakPoint(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> bool {
        // Get the break point info object for this code offset.
        let break_point_info = Self::GetBreakPointInfo(this, isolate, source_position);
        // If there is no break point info object or no break points in the break
        // point info object there is no break point at this code offset.
        if IsUndefined(break_point_info) {
            return false;
        }
        BreakPointInfo::GetBreakPointCount(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                break_point_info,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
        ) > 0
    }

    /// Get the break point info object for a source position.
    /// Get the break point info object for this source position.
    pub unsafe fn GetBreakPointInfo(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> Tagged_Object {
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::break_points(this).op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::break_points(this).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        Self::break_points(this).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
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

    /// Attempt to clear a break point. Return true if successful.
    pub unsafe fn ClearBreakPoint(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if IsUndefined(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                continue;
            }
            let break_point_info = DirectHandle::<BreakPointInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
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

    /// Set a break point.
    pub unsafe fn SetBreakPoint(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        source_position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) {
        let break_point_info = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::GetBreakPointInfo(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                source_position,
            ),
            isolate,
        );
        if !IsUndefined(break_point_info.internal_op_deref_const_1a7e3()) {
            BreakPointInfo::SetBreakPoint(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, BreakPointInfo>(
                    break_point_info,
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point,
            );
            return;
        }
        // Adding a new break point for a code offset which did not have any
        // break points before. Try to find a free slot.
        let mut index = __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < break_points_len {
            if IsUndefined(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                index = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !index.__Cr_to_bool_const_b2e93() {
            // No free slot - extend break point info array.
            let old_break_points = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let new_break_points = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    break_points_len.wrapping_add(Self::kEstimatedNofBreakPointsInFunction as u32),
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            Self::set_break_points(
                debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_break_points.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            for i in 0..break_points_len {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_break_points.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        old_break_points.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    kDefaultMode,
                );
            }
            index = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(break_points_len);
        }
        // Allocate new BreakPointInfo object and set the break point.
        let new_break_point_info = Factory::NewBreakPointInfo(Isolate::factory(isolate), source_position);
        BreakPointInfo::SetBreakPoint(isolate, new_break_point_info, break_point);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index),
            Tagged_Object::new_TaggedImpl_1_usize(new_break_point_info.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }

    /// Get the break point objects for a source position.
    pub unsafe fn GetBreakPoints(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> DirectHandle<Object> {
        let break_point_info = Self::GetBreakPointInfo(this, isolate, source_position);
        if IsUndefined(break_point_info) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                BreakPointInfo::break_points(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                        break_point_info,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base
                .base,
            ),
            isolate,
        )
    }

    /// Get the number of break points for this function.
    /// Get the total number of break points.
    pub unsafe fn GetBreakPointCount(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let mut count: u32 = 0;
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::break_points(this).op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::break_points(this).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        Self::break_points(this).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                count = count.wrapping_add(BreakPointInfo::GetBreakPointCount(break_point_info.op_arrow(), isolate));
            }
        }
        count
    }

    /// Find the break point info holding this break point object.
    pub unsafe fn FindBreakPointInfo(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> DirectHandle<Object> {
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !IsUndefined(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info = DirectHandle::<BreakPointInfo>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPointInfo>(
                        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                            Self::break_points(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                if BreakPointInfo::HasBreakPoint(isolate, break_point_info, break_point) {
                    return DirectHandle::<Object>::new_T_669::<BreakPointInfo>(break_point_info);
                }
            }
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }

    // --- Block Coverage ---
    // ----------------------

    pub unsafe fn HasCoverageInfo(this: *const Self) -> bool { Self::flags(this, kRelaxedLoad).has_coverage_info() }

    /// Clears all fields related to block coverage.
    pub unsafe fn ClearCoverageInfo(this: *mut Self, isolate: *mut Isolate) {
        if Self::HasCoverageInfo(this) {
            Self::set_coverage_info(
                this,
                Tagged_Union_CoverageInfo_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            let new_flags = Self::flags(this, kRelaxedLoad).with_has_coverage_info(false);
            Self::set_flags(this, new_flags, kRelaxedStore);
        }
    }

    pub unsafe fn GetSideEffectState(this: *mut Self, isolate: *mut Isolate) -> DebugInfo_SideEffectState {
        if Self::side_effect_state(this) == Self::kNotComputed as i32 {
            let has_no_side_effect = DebugEvaluate::FunctionGetSideEffectState(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(Self::shared(this), isolate),
            );
            Self::set_side_effect_state(this, has_no_side_effect as i32);
        }
        Self::side_effect_state(this) as DebugInfo_SideEffectState
    }
}

pub unsafe fn IsEqual(
    break_point1: internal_Tagged_c3d49<BreakPoint>,
    break_point2: internal_Tagged_c3d49<BreakPoint>,
) -> bool {
    BreakPoint::id(break_point1.op_arrow()) == BreakPoint::id(break_point2.op_arrow())
}

impl BreakPointInfo {
    /// Removes a break point.
    /// Remove the specified break point object.
    pub unsafe fn ClearBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there are no break points just ignore.
        if IsUndefined_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return;
        }
        // If there is a single break point clear it if it is the same.
        if !IsFixedArray_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            if IsEqual(
                internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, BreakPoint>(
                    Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            ) {
                Self::set_break_points(
                    break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    <internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>>::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        // If there are multiple break points shrink the array
        let old_array = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, FixedArray>(
                Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let old_array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                old_array_len.wrapping_sub(1),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut found_count: u32 = 0;
        for i in 0..old_array_len {
            if IsEqual(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            ) {
                found_count = found_count.wrapping_add(1);
            } else {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i.wrapping_sub(found_count),
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    kDefaultMode,
                );
            }
        }
        // If the break point was found in the list change it.
        if found_count > 0 {
            Self::set_break_points(
                break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>>::internal_new_T_674_418ab::<FixedArray>(
                    new_array.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Set a break point.
    /// Add the specified break point object.
    pub unsafe fn SetBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there was no break point objects before just set it.
        if IsUndefined_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            Self::set_break_points(
                break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>>::internal_new_T_674_418ab::<BreakPoint>(
                    break_point.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was one break point object before replace with array.
        if !IsFixedArray_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            if IsEqual(
                internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, BreakPoint>(
                    Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            ) {
                return;
            }
            let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    2,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .base,
                ),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                Tagged_Object::new_TaggedImpl_1_usize(break_point.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            Self::set_break_points(
                break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                <internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>>::internal_new_T_674_418ab::<FixedArray>(
                    array.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was more than one break point before extend array.
        let old_array = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, FixedArray>(
                Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let old_array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                old_array_len.wrapping_add(1),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for i in 0..old_array_len {
            // If the break point was there before just ignore.
            if IsEqual(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            ) {
                return;
            }
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    old_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                kDefaultMode,
            );
        }
        // Add the new break point.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            old_array_len,
            Tagged_Object::new_TaggedImpl_1_usize(break_point.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        Self::set_break_points(
            break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            <internal_Tagged_351e1<Union_FixedArray_BreakPoint_Undefined>>::internal_new_T_674_418ab::<FixedArray>(
                new_array.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Check if break point info has this break point.
    pub unsafe fn HasBreakPoint(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        // No break point.
        if IsUndefined_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return false;
        }
        // Single break point.
        if !IsFixedArray_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return IsEqual(
                internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, BreakPoint>(
                    Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            );
        }
        // Multiple break points.
        let array = internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, FixedArray>(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..array_len {
            if IsEqual(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                break_point.internal_op_deref_const_6bcd5(),
            ) {
                return true;
            }
        }
        false
    }

    /// Check if break point info has break point with this id.
    pub unsafe fn GetBreakPointById(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        breakpoint_id: i32,
    ) -> MaybeDirectHandle<BreakPoint> {
        // No break point.
        if IsUndefined_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return MaybeDirectHandle::<BreakPoint>::new();
        }
        // Single break point.
        if !IsFixedArray_Tagged_HeapObject(
            Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let breakpoint =
                internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, BreakPoint>(
                    Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
            if BreakPoint::id(breakpoint.op_arrow()) == breakpoint_id {
                return MaybeDirectHandle::<BreakPoint>::new_T_259::<BreakPoint>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<BreakPoint>(breakpoint, isolate),
                );
            }
        } else {
            // Multiple break points.
            let array = internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, FixedArray>(
                Self::break_points(break_point_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                array.op_arrow() as *const FixedArrayBase,
            ));
            for i in 0..array_len {
                let breakpoint = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BreakPoint>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if BreakPoint::id(breakpoint.op_arrow()) == breakpoint_id {
                    return MaybeDirectHandle::<BreakPoint>::new_T_259::<BreakPoint>(
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<BreakPoint>(breakpoint, isolate),
                    );
                }
            }
        }
        MaybeDirectHandle::<BreakPoint>::new()
    }

    /// Get the number of break points for this code offset.
    /// Get the number of break points.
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
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_BreakPoint_Undefined, FixedArray>(
                Self::break_points(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const FixedArrayBase,
        ))
    }
}

impl CoverageInfo {
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, slots: *const ZoneVector<SourceRange>) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).coverage_info_map());
        (*this).slot_count_ = ZoneVector::<SourceRange>::size(slots) as i32;
        for i in 0..(*this).slot_count_ {
            let range = *ZoneVector::<SourceRange>::op_index_const(slots, i as usize);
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

    /// Print debug info.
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
            i += 1;
        }
    }
}

impl StackFrameInfo {
    pub unsafe fn GetSourcePosition(info: DirectHandle<Self>) -> i32 {
        if IsScript_Tagged_HeapObject(
            Self::shared_or_script(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return Self::bytecode_offset_or_source_position(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        let isolate = Isolate::Current();
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<SharedFunctionInfo, Script>,
                SharedFunctionInfo,
            >(
                Self::shared_or_script(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared);
        let source_position = AbstractCode::SourcePosition(
            SharedFunctionInfo::abstract_code(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
                .op_arrow(),
            isolate,
            Self::bytecode_offset_or_source_position(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Self::set_shared_or_script(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_SharedFunctionInfo_Script::internal_new_T_674_418ab::<Script>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_bytecode_offset_or_source_position(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            source_position,
        );
        source_position
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo {
    pub base: ExposedTrustedObject,
    pub shared_: TaggedMember<SharedFunctionInfo>,
    pub debugger_hints_: SmiBitFieldMember<DebugInfo_DebuggerHints>,
    pub break_points_: TaggedMember<FixedArray>,
    pub flags_: SmiBitFieldMember<DebugInfo_Flags>,
    pub coverage_info_: TaggedMember_Union_CoverageInfo_Undefined,
    pub original_bytecode_array_: TaggedMember_923b,
    pub debug_bytecode_array_: TaggedMember_923b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo_Flags {
    pub base: BitFieldGroup<DebugInfo_Flags, u32>,
}

impl DebugInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn has_break_info(self) -> bool {
        self.base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn with_has_break_info(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn prepared_for_debug_execution(self) -> bool {
        self.base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn with_prepared_for_debug_execution(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_coverage_info(self) -> bool {
        self.base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn with_has_coverage_info(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn break_at_entry(self) -> bool {
        self.base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn with_break_at_entry(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn can_break_at_entry(self) -> bool {
        self.base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn with_can_break_at_entry(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn debug_execution_mode(self) -> bool {
        self.base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_1b288 }>()
    }

    #[inline]
    pub unsafe fn with_debug_execution_mode(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn deoptimized_for_break_info(self) -> bool {
        self.base.internal_get_const_64_fa84f::<6, { BitField_bool_6_1::base_kMask_f0941 }>()
    }

    #[inline]
    pub unsafe fn with_deoptimized_for_break_info(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_0ffa7::<6, { BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                value,
            )
    }
}

pub type DebugInfo_Flag = u32;
impl DebugInfo {
    pub const kNone: DebugInfo_Flag = 0;
    pub const kHasBreakInfo: DebugInfo_Flag = BitField_bool_0_1::base_kMask_7f9bd;
    pub const kPreparedForDebugExecution: DebugInfo_Flag = BitField_bool_1_1::base_kMask_abb4b;
    pub const kHasCoverageInfo: DebugInfo_Flag = BitField_bool_2_1::base_kMask_79836;
    pub const kBreakAtEntry: DebugInfo_Flag = BitField_bool_3_1::base_kMask_5ca20;
    pub const kCanBreakAtEntry: DebugInfo_Flag = BitField_bool_4_1::base_kMask_3af7d;
    pub const kDebugExecutionMode: DebugInfo_Flag = BitField_bool_5_1::base_kMask_1b288;
    pub const kDeoptimizedForBreakInfo: DebugInfo_Flag = BitField_bool_6_1::base_kMask_f0941;
}

// --- Debug execution ---
// -----------------------

pub type DebugInfo_ExecutionMode = u8;
impl DebugInfo {
    pub const kBreakpoints: DebugInfo_ExecutionMode = 0;
    pub const kSideEffects: DebugInfo_ExecutionMode = Self::kDebugExecutionMode as u8;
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
    pub base: BitFieldGroup<DebugInfo_DebuggerHints, u32>,
}

impl DebugInfo_DebuggerHints {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

impl DebugInfo {
    pub const kNoDebuggingId: i32 = 0;

    pub const kEstimatedNofBreakPointsInFunction: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointInfo {
    pub base: Struct,
    pub source_position_: TaggedMember<Smi>,
    pub break_points_: TaggedMember<Union_FixedArray_BreakPoint_Undefined>,
}

/// Layout of a single slot within CoverageInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfoSlot {
    pub start_source_position: i32,
    pub end_source_position: i32,
    pub block_count: i32,
    pub padding: i32,
}

const _: () = assert!(size_of::<CoverageInfoSlot>() == 16);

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

    /// Computes the size for a CoverageInfo instance of a given length.
    #[inline]
    pub unsafe fn SizeFor(slot_count: i32) -> i32 {
        ((Self::OffsetOfDataStart_CoverageInfo() as isize)
            .wrapping_add((slot_count as isize).wrapping_mul(size_of::<CoverageInfoSlot>() as isize))
            .wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPoint {
    pub base: Struct,
    pub id_: TaggedMember<Smi>,
    pub condition_: TaggedMember<String_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo {
    pub base: Struct,
    pub shared_or_script_: TaggedMember_Union_SharedFunctionInfo_Script,
    pub function_name_: TaggedMember<String_>,
    pub flags_: SmiBitFieldMember<StackFrameInfo_Flags>,
    pub bytecode_offset_or_source_position_: TaggedMember<Smi>,
}
// Wasm wire byte offsets are 0-indexed instruction positions within a module
// buffer of max size kV8MaxWasmModuleSize (1 GiB). The maximum possible
// offset is kV8MaxWasmModuleSize - 1, which fits exactly within a signed
// 31-bit Smi.
const _: () = assert!(kV8MaxWasmModuleSize - 1 <= Smi::kMaxValue as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo_Flags {
    pub base: BitFieldGroup<StackFrameInfo_Flags, u32>,
}

impl StackFrameInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool {
        self.base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn with_is_constructor(self, value: bool) -> Self {
        self.base.internal_with_BitField_bool_0_1_bool_const_70_f816a(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceInfo {
    pub base: Struct,
    pub id_: TaggedMember<Smi>,
    pub frames_: TaggedMember<FixedArray>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorStackData {
    pub base: Struct,
    pub raw_data_for_call_site_infos_or_formatted_stack_: TaggedMember<Union_Smi_FixedArray_bcbc>,
    pub stack_trace_: TaggedMember<StackTraceInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScopeInfo {
    pub base: Struct,
    pub numeric_data_: TaggedMember<ByteArray>,
    pub string_table_: TaggedMember<FixedArray>,
}

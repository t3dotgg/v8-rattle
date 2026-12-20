// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/debug-objects-inl.h, src/objects/debug-objects.cc, src/objects/debug-objects.h

use crate::lib::memory::UniquePtrArray_2;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BitField,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, OBJECT_ALIGNMENT_MASK, RELAXED_LOAD, RELAXED_STORE,
    RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::copies::lib::memory::eq_i8;
use crate::src::copies::lib::ostream::endl;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, RedirectActiveFunctionsMode};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{
    ConstructWithId, ConstructWithIndex, ConstructWithInternal, ConstructWithSharedOrScript, FactoryBase,
};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_fixed_array, is_fixed_array_heap_object, is_script_heap_object,
    is_shared_function_info_heap_object,
};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSAny, Union, Union3, UnionBigIntFixedArray};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MODULE_SIZE;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo {
    pub base: ExposedTrustedObject,
    pub shared: TaggedMember<SharedFunctionInfo>,
    pub debugger_hints: SmiBitFieldMember<DebuggerHints>,
    pub break_points: TaggedMember<FixedArray>,
    pub flags: SmiBitFieldMember<DebugInfoFlags>,
    pub coverage_info: TaggedMember<Union<CoverageInfo, Undefined>>,
    pub original_bytecode_array: TaggedMember<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>,
    pub debug_bytecode_array: TaggedMember<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoFlags {
    pub base: BitFieldGroup<DebugInfoFlags, u32>,
}

impl DebugInfoFlags {
    #[inline]
    pub unsafe fn has_break_info(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_break_info(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn prepared_for_debug_execution(self) -> bool {
        self.base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_prepared_for_debug_execution(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_coverage_info(self) -> bool {
        self.base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_coverage_info(self, value: bool) -> Self {
        self.base.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn break_at_entry(self) -> bool {
        self.base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_break_at_entry(self, value: bool) -> Self {
        self.base.with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn can_break_at_entry(self) -> bool {
        self.base.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_can_break_at_entry(self, value: bool) -> Self {
        self.base.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn debug_execution_mode(self) -> bool {
        self.base.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_debug_execution_mode(self, value: bool) -> Self {
        self.base.with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn deoptimized_for_break_info(self) -> bool {
        self.base.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_deoptimized_for_break_info(self, value: bool) -> Self {
        self.base.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value)
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugInfoFlag {
    None = 0,
    HasBreakInfo,
    PreparedForDebugExecution,
    HasCoverageInfo = 4,
    BreakAtEntry = 8,
    CanBreakAtEntry = 16,
    DebugExecutionMode = 32,
    DeoptimizedForBreakInfo = 64,
}

// --- Debug execution ---
// -----------------------

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    Breakpoints = 0,
    SideEffects = 32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideEffectState {
    NotComputed = 0,
    HasSideEffects = 1,
    RequiresRuntimeChecks = 2,
    HasNoSideEffect = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerHints {
    pub base: BitFieldGroup<DebuggerHints, u32>,
}

impl DebugInfoFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl SideEffectState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::HasNoSideEffect as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl DebuggerHints {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl DebugInfo {
    pub const NO_DEBUGGING_ID: i32 = 0;

    pub const ESTIMATED_NOF_BREAK_POINTS_IN_FUNCTION: i32 = 4;
}

rt::forward!(DebugInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);
rt::forward!(DebuggerHints as New<u32>: new(p1: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointInfo {
    pub base: Struct,
    pub source_position: TaggedMember<Smi>,
    pub break_points: TaggedMember<Union3<FixedArray, BreakPoint, Undefined>>,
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
    pub slot_count: i32,
    pub flexible_array_member_data: [CoverageInfoSlot; 0],
}

impl CoverageInfo {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn slots(this: *const Self) -> *const [CoverageInfoSlot; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn slots_mut(this: *mut Self) -> *mut [CoverageInfoSlot; 0] {
        &raw mut (*this).flexible_array_member_data
    }

    /// Computes the size for a CoverageInfo instance of a given length.
    #[inline]
    pub unsafe fn size_for(slot_count: i32) -> i32 {
        ((Self::offset_of_data_start() as isize)
            .wrapping_add((slot_count as isize).wrapping_mul(size_of::<CoverageInfoSlot>() as isize))
            .wrapping_add(OBJECT_ALIGNMENT_MASK)
            & !OBJECT_ALIGNMENT_MASK) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPoint {
    pub base: Struct,
    pub id: TaggedMember<Smi>,
    pub condition: TaggedMember<String>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo {
    pub base: Struct,
    pub shared_or_script: TaggedMember<Union<SharedFunctionInfo, Script>>,
    pub function_name: TaggedMember<String>,
    pub flags: SmiBitFieldMember<StackFrameInfoFlags>,
    pub bytecode_offset_or_source_position: TaggedMember<Smi>,
}
// Wasm wire byte offsets are 0-indexed instruction positions within a module
// buffer of max size V8_MAX_WASM_MODULE_SIZE (1 GiB). The maximum possible
// offset is V8_MAX_WASM_MODULE_SIZE - 1, which fits exactly within a signed
// 31-bit Smi.
const _: () = assert!(V8_MAX_WASM_MODULE_SIZE - 1 <= Smi::MAX_VALUE as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfoFlags {
    pub base: BitFieldGroup<StackFrameInfoFlags, u32>,
}

impl StackFrameInfoFlags {
    #[inline]
    pub unsafe fn is_constructor(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_constructor(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(StackFrameInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceInfo {
    pub base: Struct,
    pub id: TaggedMember<Smi>,
    pub frames: TaggedMember<FixedArray>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorStackData {
    pub base: Struct,
    pub raw_data_for_call_site_infos_or_formatted_stack: TaggedMember<UnionBigIntFixedArray>,
    pub stack_trace: TaggedMember<StackTraceInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScopeInfo {
    pub base: Struct,
    pub numeric_data: TaggedMember<ByteArray>,
    pub string_table: TaggedMember<FixedArray>,
}

impl BreakPointInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, source_position: i32) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).break_point_info_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).source_position, Smi::from_int(source_position));
        <TaggedMember<Union3<FixedArray, BreakPoint, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
        >(&raw mut (*this).break_points, AllocationWitness::roots(witness).undefined_value());
    }
}

rt::forward!(BreakPointInfo as ConstructWithIndex<i32>: construct(this: *mut Self, witness: *const AllocationWitness, source_position: i32) = Self::construct);

impl BreakPointInfo {
    /// Accessors
    #[inline]
    pub unsafe fn source_position(this: *const Self) -> i32 { (*this).source_position.load_smi().value() }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>> {
        (*this).break_points.load_2()
    }

    #[inline]
    pub unsafe fn set_break_points(
        this: *mut Self,
        value: TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<FixedArray, BreakPoint, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).break_points,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl BreakPoint {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, id: i32, condition: Tagged<String>) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).break_point_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).id, Smi::from_int(id));
        <TaggedMember<String>>::construct_with_witness::<Tagged<String>>(
            &raw mut (*this).condition,
            witness,
            condition,
        );
    }
}

rt::forward!(BreakPoint as ConstructWithId<i32, String>: construct(this: *mut Self, witness: *const AllocationWitness, id: i32, condition: Tagged<String>) = Self::construct);

impl BreakPoint {
    /// Accessors
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id.load_smi().value() }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> Tagged<String> { (*this).condition.load() }
}

impl DebugInfo {
    #[inline]
    pub unsafe fn shared(this: *const Self) -> Tagged<SharedFunctionInfo> { (*this).shared.load() }

    #[inline]
    pub unsafe fn set_shared(this: *mut Self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        <TaggedMember<SharedFunctionInfo>>::store(
            &raw mut (*this).shared,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn debugger_hints(this: *const Self) -> DebuggerHints { (*this).debugger_hints.load() }

    #[inline]
    pub unsafe fn set_debugger_hints(this: *mut Self, value: DebuggerHints) {
        SmiBitFieldMember::<DebuggerHints>::store(&raw mut (*this).debugger_hints, value);
    }

    #[inline]
    pub unsafe fn break_points(this: *const Self) -> Tagged<FixedArray> { (*this).break_points.load() }

    #[inline]
    pub unsafe fn set_break_points(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).break_points, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> DebugInfoFlags {
        SmiBitFieldMember::<DebugInfoFlags>::relaxed_load(&raw const (*this).flags)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: DebugInfoFlags, p2: RelaxedStoreTag) {
        SmiBitFieldMember::<DebugInfoFlags>::relaxed_store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn coverage_info(this: *const Self) -> TaggedUnion<Union<CoverageInfo, Undefined>> {
        (*this).coverage_info.load_2()
    }

    #[inline]
    pub unsafe fn set_coverage_info(
        this: *mut Self,
        value: TaggedUnion<Union<CoverageInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<CoverageInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).coverage_info,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn original_bytecode_array(this: *const Self, p1: AcquireLoadTag) -> Tagged<BytecodeArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
            Tagged<BytecodeArray>,
            BytecodeArray,
            Union<Smi, BytecodeArray>,
        >(TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::acquire_load::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
        >(&raw const (*this).original_bytecode_array))
    }

    #[inline]
    pub unsafe fn set_original_bytecode_array(
        this: *mut Self,
        value: Tagged<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::release_store::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
        >(
            &raw mut (*this).original_bytecode_array,
            &raw mut (*this).base.base.base,
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged::<BytecodeArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_original_bytecode_array(this: *mut Self) {
        TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::store_heap_object_ptr_2(
            &raw mut (*this).original_bytecode_array,
            &raw mut (*this).base.base.base,
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn debug_bytecode_array(this: *const Self) -> Tagged<BytecodeArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
            Tagged<BytecodeArray>,
            BytecodeArray,
            Union<Smi, BytecodeArray>,
        >((*this).debug_bytecode_array.load_3())
    }

    #[inline]
    pub unsafe fn debug_bytecode_array_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged<BytecodeArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
            Tagged<BytecodeArray>,
            BytecodeArray,
            Union<Smi, BytecodeArray>,
        >(TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::acquire_load::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
        >(&raw const (*this).debug_bytecode_array))
    }

    #[inline]
    pub unsafe fn set_debug_bytecode_array(
        this: *mut Self,
        value: Tagged<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::release_store::<
            TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>,
        >(
            &raw mut (*this).debug_bytecode_array,
            &raw mut (*this).base.base.base,
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged::<BytecodeArray>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_debug_bytecode_array(this: *const Self) -> bool {
        (*this).debug_bytecode_array.load_3().base.base.ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn clear_debug_bytecode_array(this: *mut Self) {
        TaggedMember::<Union<Smi, BytecodeArray>, TrustedSpaceCompressionScheme>::store_heap_object_ptr_2(
            &raw mut (*this).debug_bytecode_array,
            &raw mut (*this).base.base.base,
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_side_effect_state(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_i32::<0, 2, { <BitField<i32, 0, 2>>::MASK_I32 }, { <BitField<i32, 0, 2>>::MAX }, { BIT_FIELD_SHIFT_0 }>(value));
    }

    /// Indicates the side effect state.
    #[inline]
    pub unsafe fn side_effect_state(this: *const Self) -> i32 {
        Self::debugger_hints(this)
            .base
            .get::<i32, 0, 2, { <BitField<i32, 0, 2>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }, 0, 0>()
    }

    // --- Debugger hint flags ---
    // ---------------------------

    /// Indicates that the function should be skipped during stepping.
    #[inline]
    pub unsafe fn debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(
            this,
            Self::debugger_hints(this)
                .base
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that |debug_is_blackboxed| has been computed and set.
    #[inline]
    pub unsafe fn computed_debug_is_blackboxed(this: *const Self) -> bool {
        Self::debugger_hints(this).base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_computed_debug_is_blackboxed(this: *mut Self, value: bool) {
        Self::set_debugger_hints(
            this,
            Self::debugger_hints(this)
                .base
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value),
        );
    }

    /// Id assigned to the function for debugging.
    /// This could also be implemented as a weak hash table.
    #[inline]
    pub unsafe fn debugging_id(this: *const Self) -> i32 {
        Self::debugger_hints(this)
            .base
            .get::<i32, 4, 20, { <BitField<i32, 4, 20>>::MASK_I32 }, { BIT_FIELD_SHIFT_4 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_debugging_id(this: *mut Self, value: i32) {
        Self::set_debugger_hints(this, Self::debugger_hints(this).base.with_i32::<4, 20, { <BitField<i32, 4, 20>>::MASK_I32 }, { <BitField<i32, 4, 20>>::MAX }, { BIT_FIELD_SHIFT_4 }>(value));
    }

    /// Specifies whether the associated function has an instrumented bytecode
    /// array. If so, original_bytecode_array returns the non-instrumented bytecode,
    /// and debug_bytecode_array returns the instrumented bytecode.
    #[inline]
    pub unsafe fn has_instrumented_bytecode_array(this: *mut Self) -> bool { Self::has_debug_bytecode_array(this) }

    #[inline]
    pub unsafe fn original_bytecode_array_isolate(this: *mut Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        Self::original_bytecode_array(this, ACQUIRE_LOAD)
    }

    #[inline]
    pub unsafe fn debug_bytecode_array_with_isolate(this: *mut Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        let result = Self::debug_bytecode_array_with_acquire_load_tag(this, ACQUIRE_LOAD);
        result
    }
}

impl StackFrameInfo {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        shared_or_script: TaggedUnion<Union<SharedFunctionInfo, Script>>,
        bytecode_offset_or_source_position: i32,
        function_name: Tagged<String>,
        is_constructor: bool,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).stack_frame_info_map());
        <TaggedMember<Union<SharedFunctionInfo, Script>>>::construct_with_witness::<
            TaggedUnion<Union<SharedFunctionInfo, Script>>,
        >(&raw mut (*this).shared_or_script, witness, shared_or_script);
        <TaggedMember<String>>::construct_with_witness::<Tagged<String>>(
            &raw mut (*this).function_name,
            witness,
            function_name,
        );
        SmiBitFieldMember::<StackFrameInfoFlags>::construct(
            &raw mut (*this).flags,
            StackFrameInfoFlags::new().with_is_constructor(is_constructor),
        );
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).bytecode_offset_or_source_position,
            Smi::from_int(bytecode_offset_or_source_position),
        );
    }
}

rt::forward!(StackFrameInfo as ConstructWithSharedOrScript<TaggedUnion<Union<SharedFunctionInfo, Script>>, i32, String, bool>: construct(this: *mut Self, witness: *const AllocationWitness, shared_or_script: TaggedUnion<Union<SharedFunctionInfo, Script>>, bytecode_offset_or_source_position: i32, function_name: Tagged<String>, is_constructor: bool) = Self::construct);

impl StackFrameInfo {
    #[inline]
    pub unsafe fn shared_or_script(this: *const Self) -> TaggedUnion<Union<SharedFunctionInfo, Script>> {
        (*this).shared_or_script.load_2()
    }

    #[inline]
    pub unsafe fn set_shared_or_script(
        this: *mut Self,
        value: TaggedUnion<Union<SharedFunctionInfo, Script>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<SharedFunctionInfo, Script>>>::store_heap_object_ptr(
            &raw mut (*this).shared_or_script,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_name(this: *const Self) -> Tagged<String> { (*this).function_name.load() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> StackFrameInfoFlags { (*this).flags.load() }

    /// The script for the stack frame.
    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged<Script> {
        let mut object = Self::shared_or_script(this).base;
        if is_shared_function_info_heap_object(object) {
            object = SharedFunctionInfo::script(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(object).arrow(),
            );
        }
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(object)
    }

    /// The bytecode offset or source position for the stack frame.
    #[inline]
    pub unsafe fn bytecode_offset_or_source_position(this: *const Self) -> i32 {
        (*this).bytecode_offset_or_source_position.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_or_source_position(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).bytecode_offset_or_source_position,
            &raw mut (*this).base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Indicates that the frame corresponds to a 'new' invocation.
    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { Self::flags(this).is_constructor() }
}

impl StackTraceInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, id: i32, frames: Tagged<FixedArray>) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).stack_trace_info_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).id, Smi::from_int(id));
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).frames,
            witness,
            frames,
        );
    }
}

rt::forward!(StackTraceInfo as ConstructWithId<i32, FixedArray>: construct(this: *mut Self, witness: *const AllocationWitness, id: i32, frames: Tagged<FixedArray>) = Self::construct);

impl StackTraceInfo {
    /// Accessors
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id.load_smi().value() }

    #[inline]
    pub unsafe fn frames(this: *const Self) -> Tagged<FixedArray> { (*this).frames.load() }

    /// Access to the stack frames.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::frames(this).arrow() as *const FixedArrayBase
        )) as i32
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> Tagged<StackFrameInfo> {
        cast::<TaggedObject, Tagged<StackFrameInfo>, StackFrameInfo, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                Self::frames(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index as u32,
            ),
        )
    }
}

impl ErrorStackData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_data_for_call_site_infos_or_formatted_stack: TaggedUnion<UnionBigIntFixedArray, TaggedObject>,
        stack_trace: Tagged<StackTraceInfo>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).error_stack_data_map());
        <TaggedMember<UnionBigIntFixedArray>>::construct_with_witness::<TaggedUnion<UnionBigIntFixedArray, TaggedObject>>(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack,
            witness,
            raw_data_for_call_site_infos_or_formatted_stack,
        );
        <TaggedMember<StackTraceInfo>>::construct_with_witness::<Tagged<StackTraceInfo>>(
            &raw mut (*this).stack_trace,
            witness,
            stack_trace,
        );
    }

    #[inline]
    pub unsafe fn has_formatted_stack(this: *const Self) -> bool {
        !is_fixed_array(Self::raw_data_for_call_site_infos_or_formatted_stack(this).base)
    }

    #[inline]
    pub unsafe fn formatted_stack(this: *const Self) -> TaggedUnion<JSAny, TaggedObject> {
        cast::<
            TaggedUnion<UnionBigIntFixedArray, TaggedObject>,
            TaggedUnion<JSAny, TaggedObject>,
            JSAny,
            UnionBigIntFixedArray,
        >(
            <TaggedMember<UnionBigIntFixedArray>>::relaxed_load::<TaggedUnion<UnionBigIntFixedArray, TaggedObject>>(
            &raw const (*this).raw_data_for_call_site_infos_or_formatted_stack,
        )
        )
    }

    #[inline]
    pub unsafe fn set_formatted_stack(
        this: *mut Self,
        value: TaggedUnion<JSAny, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionBigIntFixedArray>>::relaxed_store::<TaggedUnion<UnionBigIntFixedArray, TaggedObject>>(
            &raw mut (*this).raw_data_for_call_site_infos_or_formatted_stack,
            &raw mut (*this).base.base,
            TaggedUnion::<UnionBigIntFixedArray, TaggedObject>::from_tagged_union::<JSAny>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_raw_data_for_call_site_infos(this: *const Self) -> bool { !Self::has_formatted_stack(this) }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedUnion<UnionBigIntFixedArray, TaggedObject>, Tagged<FixedArray>, FixedArray, UnionBigIntFixedArray>(
            Self::raw_data_for_call_site_infos_or_formatted_stack(this),
        )
    }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos_or_formatted_stack(
        this: *const Self,
    ) -> TaggedUnion<UnionBigIntFixedArray, TaggedObject> {
        (*this).raw_data_for_call_site_infos_or_formatted_stack.load_3()
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> Tagged<StackTraceInfo> { (*this).stack_trace.load() }
}

impl DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        numeric_data: Tagged<ByteArray>,
        string_table: Tagged<FixedArray>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).debug_script_scope_info_map());
        <TaggedMember<ByteArray>>::construct_with_witness::<Tagged<ByteArray>>(
            &raw mut (*this).numeric_data,
            witness,
            numeric_data,
        );
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).string_table,
            witness,
            string_table,
        );
    }
}

rt::forward!(DebugScriptScopeInfo as ConstructWithInternal<Tagged<ByteArray>, Tagged<FixedArray>>: construct(this: *mut Self, witness: *const AllocationWitness, numeric_data: Tagged<ByteArray>, string_table: Tagged<FixedArray>) = Self::construct);

impl DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn numeric_data(this: *const Self) -> Tagged<ByteArray> { (*this).numeric_data.load() }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> Tagged<FixedArray> { (*this).string_table.load() }
}

impl CoverageInfo {
    /// CoverageInfo.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { (*this).slot_count }

    #[inline]
    pub unsafe fn slots_start_source_position(this: *const Self, i: i32) -> i32 {
        (*(Self::slots(this) as *const CoverageInfoSlot).offset(i as isize)).start_source_position
    }

    #[inline]
    pub unsafe fn slots_end_source_position(this: *const Self, i: i32) -> i32 {
        (*(Self::slots(this) as *const CoverageInfoSlot).offset(i as isize)).end_source_position
    }

    #[inline]
    pub unsafe fn slots_block_count(this: *const Self, i: i32) -> i32 {
        (*(Self::slots(this) as *const CoverageInfoSlot).offset(i as isize)).block_count
    }

    #[inline]
    pub unsafe fn set_slots_block_count(this: *mut Self, i: i32, value: i32) {
        (*(Self::slots_mut(this) as *mut CoverageInfoSlot).offset(i as isize)).block_count = value;
    }
}

impl DebugInfo {
    /// DebugInfo can be detached from the SharedFunctionInfo iff it is empty.
    pub unsafe fn is_empty(this: *const Self) -> bool {
        Self::flags(this, RELAXED_LOAD).base.to_u32() == DebugInfoFlag::None as u32
            && Self::debugger_hints(this).base.to_u32() == 0
    }

    // --- Break points ---
    // --------------------

    pub unsafe fn has_break_info(this: *const Self) -> bool { Self::flags(this, RELAXED_LOAD).has_break_info() }

    /// Returns current debug execution mode. Debug execution mode defines by
    /// applied to bytecode patching. False for breakpoints, true for side effect
    /// checks.
    pub unsafe fn debug_execution_mode(this: *const Self) -> ExecutionMode {
        if Self::flags(this, RELAXED_LOAD).debug_execution_mode() {
            ExecutionMode::SideEffects
        } else {
            ExecutionMode::Breakpoints
        }
    }

    pub unsafe fn set_debug_execution_mode(this: *mut Self, value: ExecutionMode) {
        Self::set_flags(
            this,
            Self::flags(this, RELAXED_LOAD).with_debug_execution_mode(matches!(value, ExecutionMode::SideEffects)),
            RELAXED_STORE,
        );
    }

    pub unsafe fn clear_break_info(this: *mut Self, isolate: *mut Isolate) {
        if Self::has_instrumented_bytecode_array(this) {
            // If the function is currently running on the stack, we need to update the
            // bytecode pointers on the stack so they point to the original
            // BytecodeArray before releasing that BytecodeArray from this DebugInfo.
            // Otherwise, it could be flushed and cause problems on resume. See v8:9067.
            {
                rt::local!(
                    redirect_visitor = RedirectActiveFunctions::construct(
                        isolate,
                        Self::shared(this),
                        RedirectActiveFunctionsMode::UseOriginalBytecode
                    )
                );
                RedirectActiveFunctions::visit_thread(
                    redirect_visitor,
                    isolate,
                    Isolate::thread_local_top_mut(isolate),
                );
                ThreadManager::iterate_archived_threads(
                    Isolate::thread_manager(isolate),
                    redirect_visitor as *mut ThreadVisitor,
                );
            }
            SharedFunctionInfo::uninstall_debug_bytecode(Self::shared(this), isolate);
        }
        Self::set_break_points(
            this,
            <Tagged<FixedArray>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let new_flags = Self::flags(this, RELAXED_LOAD)
            .with_has_break_info(false)
            .with_prepared_for_debug_execution(false)
            .with_break_at_entry(false)
            .with_can_break_at_entry(false)
            .with_debug_execution_mode(false)
            .with_deoptimized_for_break_info(false);
        Self::set_flags(this, new_flags, RELAXED_STORE);
    }

    /// Accessors to flag whether to break before entering the function.
    /// This is used to break for functions with no source, e.g. builtins.
    pub unsafe fn set_break_at_entry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_break_at_entry(true), RELAXED_STORE);
    }

    pub unsafe fn clear_break_at_entry(this: *mut Self) {
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_break_at_entry(false), RELAXED_STORE);
    }

    pub unsafe fn break_at_entry(this: *const Self) -> bool { Self::flags(this, RELAXED_LOAD).break_at_entry() }

    /// Returns whether we should be able to break before entering the function.
    /// This is true for functions with no source, e.g. builtins.
    pub unsafe fn can_break_at_entry(this: *const Self) -> bool { Self::flags(this, RELAXED_LOAD).can_break_at_entry() }

    /// Check if there is a break point at a source position.
    /// Check if there is a break point at this source position.
    pub unsafe fn has_break_point(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> bool {
        // Get the break point info object for this code offset.
        let break_point_info = Self::get_break_point_info(this, isolate, source_position);
        // If there is no break point info object or no break points in the break
        // point info object there is no break point at this code offset.
        if is_undefined_object(break_point_info) {
            return false;
        }
        BreakPointInfo::get_break_point_count(
            cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(break_point_info).arrow(),
            isolate,
        ) > 0
    }

    /// Get the break point info object for a source position.
    /// Get the break point info object for this source position.
    pub unsafe fn get_break_point_info(this: *mut Self, isolate: *mut Isolate, source_position: i32) -> TaggedObject {
        let break_points_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::break_points(this).arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::break_points(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info =
                    cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        Self::break_points(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ));
                if BreakPointInfo::source_position(break_point_info.arrow()) == source_position {
                    return TaggedObject::from_tagged_impl(break_point_info.base.base);
                }
            }
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
    }

    /// Attempt to clear a break point. Return true if successful.
    pub unsafe fn clear_break_point(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        let break_points_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::break_points(debug_info.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                continue;
            }
            let break_point_info = DirectHandle::<BreakPointInfo>::with_object(
                cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    Self::break_points(debug_info.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                isolate,
            );
            if BreakPointInfo::has_break_point(isolate, break_point_info, break_point) {
                BreakPointInfo::clear_break_point(isolate, break_point_info, break_point);
                return true;
            }
        }
        false
    }

    /// Set a break point.
    pub unsafe fn set_break_point(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        source_position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) {
        let break_point_info = DirectHandle::<Object>::with_object_object(
            Self::get_break_point_info(debug_info.arrow().arrow().arrow(), isolate, source_position),
            isolate,
        );
        if !is_undefined_object(break_point_info.deref_object()) {
            BreakPointInfo::set_break_point(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<BreakPointInfo>, BreakPointInfo, Object>(break_point_info),
                break_point,
            );
            return;
        }
        // Adding a new break point for a code offset which did not have any
        // break points before. Try to find a free slot.
        let mut index = optional::<u32>::new_2();
        let break_points_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < break_points_len {
            if is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::break_points(debug_info.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                index = optional::<u32>::from_v_ref(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !index.to_bool() {
            // No free slot - extend break point info array.
            let old_break_points = DirectHandle::<FixedArray>::with_object(
                Self::break_points(debug_info.arrow().arrow().arrow()),
                isolate,
            );
            let new_break_points = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                break_points_len.wrapping_add(Self::ESTIMATED_NOF_BREAK_POINTS_IN_FUNCTION as u32),
                AllocationType::Young,
                AllocationHint::new(),
            ));
            Self::set_break_points(
                debug_info.arrow().arrow().arrow(),
                new_break_points.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            for i in 0..break_points_len {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_break_points.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        old_break_points.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    DEFAULT_MODE,
                );
            }
            index = optional::<u32>::from_v_2(break_points_len);
        }
        // Allocate new BreakPointInfo object and set the break point.
        let new_break_point_info = Factory::new_break_point_info(Isolate::factory(isolate), source_position);
        BreakPointInfo::set_break_point(isolate, new_break_point_info, break_point);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            Self::break_points(debug_info.arrow().arrow().arrow()).arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            *optional::<u32>::deref_mut(&raw mut index),
            TaggedObject::from_tagged_impl(new_break_point_info.deref().base.base),
            DEFAULT_MODE,
        );
    }

    /// Get the break point objects for a source position.
    pub unsafe fn get_break_points(
        this: *mut Self,
        isolate: *mut Isolate,
        source_position: i32,
    ) -> DirectHandle<Object> {
        let break_point_info = Self::get_break_point_info(this, isolate, source_position);
        if is_undefined_object(break_point_info) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                BreakPointInfo::break_points(
                    cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(break_point_info).arrow(),
                )
                .base
                .base,
            ),
            isolate,
        )
    }

    /// Get the number of break points for this function.
    /// Get the total number of break points.
    pub unsafe fn get_break_point_count(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let mut count: u32 = 0;
        let break_points_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::break_points(this).arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::break_points(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info =
                    cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        Self::break_points(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ));
                count = count.wrapping_add(BreakPointInfo::get_break_point_count(break_point_info.arrow(), isolate));
            }
        }
        count
    }

    /// Find the break point info holding this break point object.
    pub unsafe fn find_break_point_info(
        isolate: *mut Isolate,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> DirectHandle<Object> {
        let break_points_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::break_points(debug_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                Self::break_points(debug_info.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info = DirectHandle::<BreakPointInfo>::with_object(
                    cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        Self::break_points(debug_info.arrow().arrow().arrow()).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )),
                    isolate,
                );
                if BreakPointInfo::has_break_point(isolate, break_point_info, break_point) {
                    return DirectHandle::<Object>::from_direct_handle_break_point_info(break_point_info);
                }
            }
        }
        DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    // --- Block Coverage ---
    // ----------------------

    pub unsafe fn has_coverage_info(this: *const Self) -> bool { Self::flags(this, RELAXED_LOAD).has_coverage_info() }

    /// Clears all fields related to block coverage.
    pub unsafe fn clear_coverage_info(this: *mut Self, isolate: *mut Isolate) {
        if Self::has_coverage_info(this) {
            Self::set_coverage_info(
                this,
                <TaggedUnion<Union<CoverageInfo, Undefined>>>::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            let new_flags = Self::flags(this, RELAXED_LOAD).with_has_coverage_info(false);
            Self::set_flags(this, new_flags, RELAXED_STORE);
        }
    }

    pub unsafe fn get_side_effect_state(this: *mut Self, isolate: *mut Isolate) -> SideEffectState {
        if Self::side_effect_state(this) == SideEffectState::NotComputed as i32 {
            let has_no_side_effect = DebugEvaluate::function_get_side_effect_state(
                isolate,
                direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(Self::shared(this), isolate),
            );
            Self::set_side_effect_state(this, has_no_side_effect as i32);
        }
        SideEffectState::from_raw(Self::side_effect_state(this) as u32)
    }
}

pub unsafe fn is_equal(break_point1: Tagged<BreakPoint>, break_point2: Tagged<BreakPoint>) -> bool {
    BreakPoint::id(break_point1.arrow()) == BreakPoint::id(break_point2.arrow())
}

impl BreakPointInfo {
    /// Removes a break point.
    /// Remove the specified break point object.
    pub unsafe fn clear_break_point(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there are no break points just ignore.
        if is_undefined(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            return;
        }
        // If there is a single break point clear it if it is the same.
        if !is_fixed_array_heap_object(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            if is_equal(
                cast::<
                    TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                    Tagged<BreakPoint>,
                    BreakPoint,
                    Union3<FixedArray, BreakPoint, Undefined>,
                >(Self::break_points(break_point_info.arrow().arrow().arrow())),
                break_point.deref(),
            ) {
                Self::set_break_points(
                    break_point_info.arrow().arrow().arrow(),
                    <TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        // If there are multiple break points shrink the array
        let old_array = DirectHandle::<FixedArray>::with_object(
            cast::<
                TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                Tagged<FixedArray>,
                FixedArray,
                Union3<FixedArray, BreakPoint, Undefined>,
            >(Self::break_points(break_point_info.arrow().arrow().arrow())),
            isolate,
        );
        let old_array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            old_array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            old_array_len.wrapping_sub(1),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut found_count: u32 = 0;
        for i in 0..old_array_len {
            if is_equal(
                cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        old_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                break_point.deref(),
            ) {
                found_count = found_count.wrapping_add(1);
            } else {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i.wrapping_sub(found_count),
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        old_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    DEFAULT_MODE,
                );
            }
        }
        // If the break point was found in the list change it.
        if found_count > 0 {
            Self::set_break_points(
                break_point_info.arrow().arrow().arrow(),
                <TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>::from_tagged::<FixedArray>(new_array.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Set a break point.
    /// Add the specified break point object.
    pub unsafe fn set_break_point(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there was no break point objects before just set it.
        if is_undefined(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            Self::set_break_points(
                break_point_info.arrow().arrow().arrow(),
                <TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>::from_tagged::<BreakPoint>(
                    break_point.deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was one break point object before replace with array.
        if !is_fixed_array_heap_object(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            if is_equal(
                cast::<
                    TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                    Tagged<BreakPoint>,
                    BreakPoint,
                    Union3<FixedArray, BreakPoint, Undefined>,
                >(Self::break_points(break_point_info.arrow().arrow().arrow())),
                break_point.deref(),
            ) {
                return;
            }
            let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                2,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(Self::break_points(break_point_info.arrow().arrow().arrow()).base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                TaggedObject::from_tagged_impl(break_point.deref().base.base),
                DEFAULT_MODE,
            );
            Self::set_break_points(
                break_point_info.arrow().arrow().arrow(),
                <TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>::from_tagged::<FixedArray>(array.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was more than one break point before extend array.
        let old_array = DirectHandle::<FixedArray>::with_object(
            cast::<
                TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                Tagged<FixedArray>,
                FixedArray,
                Union3<FixedArray, BreakPoint, Undefined>,
            >(Self::break_points(break_point_info.arrow().arrow().arrow())),
            isolate,
        );
        let old_array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            old_array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            old_array_len.wrapping_add(1),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..old_array_len {
            // If the break point was there before just ignore.
            if is_equal(
                cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        old_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                break_point.deref(),
            ) {
                return;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    old_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                DEFAULT_MODE,
            );
        }
        // Add the new break point.
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            old_array_len,
            TaggedObject::from_tagged_impl(break_point.deref().base.base),
            DEFAULT_MODE,
        );
        Self::set_break_points(
            break_point_info.arrow().arrow().arrow(),
            <TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>::from_tagged::<FixedArray>(new_array.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Check if break point info has this break point.
    pub unsafe fn has_break_point(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        // No break point.
        if is_undefined(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            return false;
        }
        // Single break point.
        if !is_fixed_array_heap_object(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            return is_equal(
                cast::<
                    TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                    Tagged<BreakPoint>,
                    BreakPoint,
                    Union3<FixedArray, BreakPoint, Undefined>,
                >(Self::break_points(break_point_info.arrow().arrow().arrow())),
                break_point.deref(),
            );
        }
        // Multiple break points.
        let array = cast::<
            TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
            Tagged<FixedArray>,
            FixedArray,
            Union3<FixedArray, BreakPoint, Undefined>,
        >(Self::break_points(break_point_info.arrow().arrow().arrow()));
        let array_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow() as *const FixedArrayBase));
        for i in 0..array_len {
            if is_equal(
                cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                break_point.deref(),
            ) {
                return true;
            }
        }
        false
    }

    /// Check if break point info has break point with this id.
    pub unsafe fn get_break_point_by_id(
        isolate: *mut Isolate,
        break_point_info: DirectHandle<Self>,
        breakpoint_id: i32,
    ) -> MaybeDirectHandle<BreakPoint> {
        // No break point.
        if is_undefined(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            return MaybeDirectHandle::new();
        }
        // Single break point.
        if !is_fixed_array_heap_object(Self::break_points(break_point_info.arrow().arrow().arrow()).base) {
            let breakpoint = cast::<
                TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                Tagged<BreakPoint>,
                BreakPoint,
                Union3<FixedArray, BreakPoint, Undefined>,
            >(Self::break_points(break_point_info.arrow().arrow().arrow()));
            if BreakPoint::id(breakpoint.arrow()) == breakpoint_id {
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<BreakPoint>, BreakPoint>(
                    breakpoint, isolate,
                ));
            }
        } else {
            // Multiple break points.
            let array = cast::<
                TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                Tagged<FixedArray>,
                FixedArray,
                Union3<FixedArray, BreakPoint, Undefined>,
            >(Self::break_points(break_point_info.arrow().arrow().arrow()));
            let array_len =
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow() as *const FixedArrayBase));
            for i in 0..array_len {
                let breakpoint = cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ));
                if BreakPoint::id(breakpoint.arrow()) == breakpoint_id {
                    return MaybeDirectHandle::from_direct_handle(
                        direct_handle_tagged::<Tagged<BreakPoint>, BreakPoint>(breakpoint, isolate),
                    );
                }
            }
        }
        MaybeDirectHandle::new()
    }

    /// Get the number of break points for this code offset.
    /// Get the number of break points.
    pub unsafe fn get_break_point_count(this: *mut Self, isolate: *mut Isolate) -> u32 {
        // No break point.
        if is_undefined(Self::break_points(this).base) {
            return 0;
        }
        // Single break point.
        if !is_fixed_array_heap_object(Self::break_points(this).base) {
            return 1;
        }
        // Multiple break points.
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            cast::<
                TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
                Tagged<FixedArray>,
                FixedArray,
                Union3<FixedArray, BreakPoint, Undefined>,
            >(Self::break_points(this))
            .arrow() as *const FixedArrayBase,
        ))
    }
}

impl CoverageInfo {
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, slots: *const ZoneVector<SourceRange>) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).coverage_info_map());
        (*this).slot_count = ZoneVector::<SourceRange>::size(slots) as i32;
        for i in 0..(*this).slot_count {
            let range = *ZoneVector::<SourceRange>::index(slots, i as usize);
            rt::new_at(
                (Self::slots_mut(this) as *mut CoverageInfoSlot).offset(i as isize),
                CoverageInfoSlot {
                    start_source_position: range.start,
                    end_source_position: range.end,
                    block_count: 0,
                    padding: 0,
                },
            );
        }
    }

    pub unsafe fn reset_block_count(this: *mut Self, slot_index: i32) {
        Self::set_slots_block_count(this, slot_index, 0);
    }

    /// Print debug info.
    pub unsafe fn coverage_info_print(
        this: *mut Self,
        os: *mut ostream,
        mut function_name: UniquePtrArray_2<[i8; 0], *mut i8>,
    ) {
        let _function_name = rt::guard(&raw mut function_name);
        print_str(os, c"Coverage info (".as_ptr());
        if eq_i8(function_name, std::ptr::null_mut::<rt::c_void>()) {
            print_str(os, c"{unknown}".as_ptr());
        } else if rt::strlen(function_name.get()) > 0 {
            print_str(os, function_name.get());
        } else {
            print_str(os, c"{anonymous}".as_ptr());
        }
        ostream::shl(print_str(os, c"):".as_ptr()), Some(endl));
        let mut i: i32 = 0;
        while i < Self::slot_count(this) {
            ostream::shl(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_i32(print_str(os, c"{".as_ptr()), Self::slots_start_source_position(this, i)),
                            c",".as_ptr(),
                        ),
                        Self::slots_end_source_position(this, i),
                    ),
                    c"}".as_ptr(),
                ),
                Some(endl),
            );
            i += 1;
        }
    }
}

impl StackFrameInfo {
    pub unsafe fn get_source_position(info: DirectHandle<Self>) -> i32 {
        if is_script_heap_object(Self::shared_or_script(info.arrow().arrow().arrow()).base) {
            return Self::bytecode_offset_or_source_position(info.arrow().arrow().arrow());
        }
        let isolate = Isolate::Current();
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            cast::<
                TaggedUnion<Union<SharedFunctionInfo, Script>>,
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
                Union<SharedFunctionInfo, Script>,
            >(Self::shared_or_script(info.arrow().arrow().arrow())),
            isolate,
        );
        SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
        let source_position = AbstractCode::source_position(
            SharedFunctionInfo::abstract_code(shared.arrow().arrow().arrow(), isolate).arrow(),
            isolate,
            Self::bytecode_offset_or_source_position(info.arrow().arrow().arrow()),
        );
        Self::set_shared_or_script(
            info.arrow().arrow().arrow(),
            <TaggedUnion<Union<SharedFunctionInfo, Script>>>::from_tagged::<Script>(cast::<
                TaggedHeapObject,
                Tagged<Script>,
                Script,
                HeapObject,
            >(
                SharedFunctionInfo::script(shared.arrow().arrow().arrow()),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_bytecode_offset_or_source_position(info.arrow().arrow().arrow(), source_position);
        source_position
    }
}

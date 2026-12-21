// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/debug-objects-inl.h, src/objects/debug-objects.cc, src/objects/debug-objects.h

use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, eq_unique_ptr_i8};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BitField,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, OBJECT_ALIGNMENT_MASK, RELAXED_LOAD, RELAXED_STORE,
    RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, RedirectActiveFunctionsMode};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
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
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSAny, Union, Union3, UnionBigIntFixedArray};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MODULE_SIZE;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(DebugInfo, base: ExposedTrustedObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoFlags {
    pub base: BitFieldGroup<DebugInfoFlags, u32>,
}

rt::derives!(DebugInfoFlags, base: BitFieldGroup<DebugInfoFlags, u32>);

impl DebugInfoFlags {
    #[inline]
    pub unsafe fn has_break_info(self) -> bool { self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_has_break_info(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn prepared_for_debug_execution(self) -> bool {
        self.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_prepared_for_debug_execution(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_coverage_info(self) -> bool {
        self.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_coverage_info(self, value: bool) -> Self {
        self.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn break_at_entry(self) -> bool { self.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_break_at_entry(self, value: bool) -> Self {
        self.with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn can_break_at_entry(self) -> bool {
        self.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_can_break_at_entry(self, value: bool) -> Self {
        self.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn debug_execution_mode(self) -> bool {
        self.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_debug_execution_mode(self, value: bool) -> Self {
        self.with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn deoptimized_for_break_info(self) -> bool {
        self.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_deoptimized_for_break_info(self, value: bool) -> Self {
        self.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value)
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

rt::derives!(DebuggerHints, base: BitFieldGroup<DebuggerHints, u32>);

impl DebugInfoFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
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
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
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

rt::derives!(BreakPointInfo, base: Struct);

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

rt::derives!(CoverageInfo, base: HeapObject);

impl CoverageInfo {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn slots_mut(&self) -> Ptr<[CoverageInfoSlot; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn slots(&self) -> Ptr<[CoverageInfoSlot; 0]> { self.flexible_array_member_data.p() }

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

rt::derives!(BreakPoint, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameInfo {
    pub base: Struct,
    pub shared_or_script: TaggedMember<Union<SharedFunctionInfo, Script>>,
    pub function_name: TaggedMember<String>,
    pub flags: SmiBitFieldMember<StackFrameInfoFlags>,
    pub bytecode_offset_or_source_position: TaggedMember<Smi>,
}

rt::derives!(StackFrameInfo, base: Struct);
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

rt::derives!(StackFrameInfoFlags, base: BitFieldGroup<StackFrameInfoFlags, u32>);

impl StackFrameInfoFlags {
    #[inline]
    pub unsafe fn is_constructor(self) -> bool { self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_constructor(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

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

rt::derives!(StackTraceInfo, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorStackData {
    pub base: Struct,
    pub raw_data_for_call_site_infos_or_formatted_stack: TaggedMember<UnionBigIntFixedArray>,
    pub stack_trace: TaggedMember<StackTraceInfo>,
}

rt::derives!(ErrorStackData, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScriptScopeInfo {
    pub base: Struct,
    pub numeric_data: TaggedMember<ByteArray>,
    pub string_table: TaggedMember<FixedArray>,
}

rt::derives!(DebugScriptScopeInfo, base: Struct);

impl BreakPointInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, source_position: i32) {
        Struct::construct(self, witness.roots().break_point_info_map());
        self.source_position.construct_from_smi(Smi::from_int(source_position));
        self.break_points.construct_from_read_only::<_, TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>>(
            witness.roots().undefined_value(),
        );
    }

    /// Accessors
    #[inline]
    pub unsafe fn source_position(&self) -> i32 { self.source_position.load_smi().value() }

    #[inline]
    pub unsafe fn break_points(&self) -> TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>> {
        self.break_points.load_2()
    }

    #[inline]
    pub unsafe fn set_break_points(
        &self,
        value: TaggedUnion<Union3<FixedArray, BreakPoint, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.break_points.store_heap_object_ptr(self.base.base.p(), value, mode);
    }
}

impl BreakPoint {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, id: i32, condition: Tagged<String>) {
        Struct::construct(self, witness.roots().break_point_map());
        self.id.construct_from_smi(Smi::from_int(id));
        self.condition.construct_with_witness(witness, condition);
    }

    /// Accessors
    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id.load_smi().value() }

    #[inline]
    pub unsafe fn condition(&self) -> Tagged<String> { self.condition.load() }
}

impl DebugInfo {
    #[inline]
    pub unsafe fn shared(&self) -> Tagged<SharedFunctionInfo> { self.shared.load() }

    #[inline]
    pub unsafe fn set_shared(&self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        self.shared.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn debugger_hints(&self) -> DebuggerHints { self.debugger_hints.load() }

    #[inline]
    pub unsafe fn set_debugger_hints(&self, value: DebuggerHints) { self.debugger_hints.store(value); }

    #[inline]
    pub unsafe fn break_points(&self) -> Tagged<FixedArray> { self.break_points.load() }

    #[inline]
    pub unsafe fn set_break_points(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.break_points.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self, p1: RelaxedLoadTag) -> DebugInfoFlags { self.flags.relaxed_load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: DebugInfoFlags, p2: RelaxedStoreTag) { self.flags.relaxed_store(value); }

    #[inline]
    pub unsafe fn coverage_info(&self) -> TaggedUnion<Union<CoverageInfo, Undefined>> { self.coverage_info.load_2() }

    #[inline]
    pub unsafe fn set_coverage_info(&self, value: TaggedUnion<Union<CoverageInfo, Undefined>>, mode: WriteBarrierMode) {
        self.coverage_info.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK(has_original_bytecode_array());
    pub unsafe fn original_bytecode_array(&self, p1: AcquireLoadTag) -> Tagged<BytecodeArray> {
        trusted_cast::<BytecodeArray, Union<Smi, BytecodeArray>, _, _>(
            self.original_bytecode_array.acquire_load::<TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>>(),
        )
    }

    #[inline]
    pub unsafe fn set_original_bytecode_array(
        &self,
        value: Tagged<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.original_bytecode_array.release_store(
            self.base.base.base.p(),
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_original_bytecode_array(&self) {
        self.original_bytecode_array.store_heap_object_ptr_2(
            self.base.base.base.p(),
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    // DCHECK(has_debug_bytecode_array());
    pub unsafe fn debug_bytecode_array(&self) -> Tagged<BytecodeArray> {
        trusted_cast::<BytecodeArray, Union<Smi, BytecodeArray>, _, _>(self.debug_bytecode_array.load_3())
    }

    #[inline]
    // DCHECK(has_debug_bytecode_array());
    pub unsafe fn debug_bytecode_array_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<BytecodeArray> {
        trusted_cast::<BytecodeArray, Union<Smi, BytecodeArray>, _, _>(
            self.debug_bytecode_array.acquire_load::<TaggedUnion<Union<Smi, BytecodeArray>, TaggedObject>>(),
        )
    }

    #[inline]
    pub unsafe fn set_debug_bytecode_array(
        &self,
        value: Tagged<BytecodeArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.debug_bytecode_array.release_store(
            self.base.base.base.p(),
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_debug_bytecode_array(&self) -> bool { self.debug_bytecode_array.load_3().ne(Smi::zero().base) }

    #[inline]
    pub unsafe fn clear_debug_bytecode_array(&self) {
        self.debug_bytecode_array.store_heap_object_ptr_2(
            self.base.base.base.p(),
            TaggedUnion::<Union<Smi, BytecodeArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_side_effect_state(&self, value: i32) {
        self.set_debugger_hints(self.debugger_hints().with::<i32, 0, 2, { <BitField<i32, 0, 2>>::MASK_I32 }, { <BitField<i32, 0, 2>>::MAX }, { BIT_FIELD_SHIFT_0 }, 0, 0>(value));
    }

    /// Indicates the side effect state.
    #[inline]
    pub unsafe fn side_effect_state(&self) -> i32 {
        self.debugger_hints().get::<i32, 0, 2, { <BitField<i32, 0, 2>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }, 0>()
    }

    // --- Debugger hint flags ---
    // ---------------------------

    /// Indicates that the function should be skipped during stepping.
    #[inline]
    pub unsafe fn debug_is_blackboxed(&self) -> bool {
        self.debugger_hints().get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_debug_is_blackboxed(&self, value: bool) {
        self.set_debugger_hints(
            self.debugger_hints()
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value),
        );
    }

    /// Indicates that |debug_is_blackboxed| has been computed and set.
    #[inline]
    pub unsafe fn computed_debug_is_blackboxed(&self) -> bool {
        self.debugger_hints().get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_computed_debug_is_blackboxed(&self, value: bool) {
        self.set_debugger_hints(
            self.debugger_hints()
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value),
        );
    }

    /// Id assigned to the function for debugging.
    /// This could also be implemented as a weak hash table.
    #[inline]
    pub unsafe fn debugging_id(&self) -> i32 {
        self.debugger_hints().get::<i32, 4, 20, { <BitField<i32, 4, 20>>::MASK_I32 }, { BIT_FIELD_SHIFT_4 }, 0>()
    }

    #[inline]
    pub unsafe fn set_debugging_id(&self, value: i32) {
        self.set_debugger_hints(self.debugger_hints().with::<i32, 4, 20, { <BitField<i32, 4, 20>>::MASK_I32 }, { <BitField<i32, 4, 20>>::MAX }, { BIT_FIELD_SHIFT_4 }, 0, 0>(value));
    }

    /// Specifies whether the associated function has an instrumented bytecode
    /// array. If so, original_bytecode_array returns the non-instrumented bytecode,
    /// and debug_bytecode_array returns the instrumented bytecode.
    #[inline]
    pub unsafe fn has_instrumented_bytecode_array(&self) -> bool { self.has_debug_bytecode_array() }

    #[inline]
    // DCHECK(has_instrumented_bytecode_array());
    pub unsafe fn original_bytecode_array_isolate(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        self.original_bytecode_array(ACQUIRE_LOAD)
    }

    #[inline]
    pub unsafe fn debug_bytecode_array_with_isolate(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        rt::dcheck!(self.has_instrumented_bytecode_array());
        let result = self.debug_bytecode_array_with_acquire_load_tag(ACQUIRE_LOAD);
        result
    }
}

impl StackFrameInfo {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        shared_or_script: TaggedUnion<Union<SharedFunctionInfo, Script>>,
        bytecode_offset_or_source_position: i32,
        function_name: Tagged<String>,
        is_constructor: bool,
    ) {
        Struct::construct(self, witness.roots().stack_frame_info_map());
        self.shared_or_script.construct_with_witness(witness, shared_or_script);
        self.function_name.construct_with_witness(witness, function_name);
        self.flags.construct(StackFrameInfoFlags::new().with_is_constructor(is_constructor));
        self.bytecode_offset_or_source_position.construct_from_smi(Smi::from_int(bytecode_offset_or_source_position));
    }

    #[inline]
    pub unsafe fn shared_or_script(&self) -> TaggedUnion<Union<SharedFunctionInfo, Script>> {
        self.shared_or_script.load_2()
    }

    #[inline]
    pub unsafe fn set_shared_or_script(
        &self,
        value: TaggedUnion<Union<SharedFunctionInfo, Script>>,
        mode: WriteBarrierMode,
    ) {
        self.shared_or_script.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn function_name(&self) -> Tagged<String> { self.function_name.load() }

    #[inline]
    pub unsafe fn flags(&self) -> StackFrameInfoFlags { self.flags.load() }

    /// The script for the stack frame.
    #[inline]
    pub unsafe fn script(&self) -> Tagged<Script> {
        let mut object = self.shared_or_script().base;
        if is_shared_function_info_heap_object(object) {
            object = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(object).script();
        }
        cast::<Script, HeapObject, _, _>(object)
    }

    /// The bytecode offset or source position for the stack frame.
    #[inline]
    pub unsafe fn bytecode_offset_or_source_position(&self) -> i32 {
        self.bytecode_offset_or_source_position.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_or_source_position(&self, value: i32) {
        self.bytecode_offset_or_source_position.store_smi(
            self.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Indicates that the frame corresponds to a 'new' invocation.
    #[inline]
    pub unsafe fn is_constructor(&self) -> bool { self.flags().is_constructor() }
}

impl StackTraceInfo {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, id: i32, frames: Tagged<FixedArray>) {
        Struct::construct(self, witness.roots().stack_trace_info_map());
        self.id.construct_from_smi(Smi::from_int(id));
        self.frames.construct_with_witness(witness, frames);
    }

    /// Accessors
    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id.load_smi().value() }

    #[inline]
    pub unsafe fn frames(&self) -> Tagged<FixedArray> { self.frames.load() }

    /// Access to the stack frames.
    #[inline]
    pub unsafe fn length(&self) -> i32 {
        // TODO(375937549): Convert to uint32_t.
        *Ptr::to(&mut self.frames().ulength()).value_move() as i32
    }

    #[inline]
    pub unsafe fn get(&self, index: i32) -> Tagged<StackFrameInfo> {
        cast::<StackFrameInfo, Object, _, _>(self.frames().get(index as u32))
    }
}

impl ErrorStackData {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        raw_data_for_call_site_infos_or_formatted_stack: TaggedUnion<UnionBigIntFixedArray, TaggedObject>,
        stack_trace: Tagged<StackTraceInfo>,
    ) {
        Struct::construct(self, witness.roots().error_stack_data_map());
        self.raw_data_for_call_site_infos_or_formatted_stack
            .construct_with_witness(witness, raw_data_for_call_site_infos_or_formatted_stack);
        self.stack_trace.construct_with_witness(witness, stack_trace);
    }

    #[inline]
    pub unsafe fn has_formatted_stack(&self) -> bool {
        !is_fixed_array(self.raw_data_for_call_site_infos_or_formatted_stack().base)
    }

    #[inline]
    // DCHECK(has_formatted_stack());
    pub unsafe fn formatted_stack(&self) -> TaggedUnion<JSAny, TaggedObject> {
        cast::<JSAny, UnionBigIntFixedArray, _, _>(
            self.raw_data_for_call_site_infos_or_formatted_stack
                .relaxed_load::<TaggedUnion<UnionBigIntFixedArray, TaggedObject>>(),
        )
    }

    #[inline]
    pub unsafe fn set_formatted_stack(&self, value: TaggedUnion<JSAny, TaggedObject>, mode: WriteBarrierMode) {
        self.raw_data_for_call_site_infos_or_formatted_stack.relaxed_store(
            self.base.base.p(),
            TaggedUnion::<UnionBigIntFixedArray, TaggedObject>::from_tagged_union_3(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_raw_data_for_call_site_infos(&self) -> bool { !self.has_formatted_stack() }

    #[inline]
    // DCHECK(has_raw_data_for_call_site_infos());
    pub unsafe fn raw_data_for_call_site_infos(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, UnionBigIntFixedArray, _, _>(self.raw_data_for_call_site_infos_or_formatted_stack())
    }

    #[inline]
    pub unsafe fn raw_data_for_call_site_infos_or_formatted_stack(
        &self,
    ) -> TaggedUnion<UnionBigIntFixedArray, TaggedObject> {
        self.raw_data_for_call_site_infos_or_formatted_stack.load_3()
    }

    #[inline]
    pub unsafe fn stack_trace(&self) -> Tagged<StackTraceInfo> { self.stack_trace.load() }
}

impl DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        numeric_data: Tagged<ByteArray>,
        string_table: Tagged<FixedArray>,
    ) {
        Struct::construct(self, witness.roots().debug_script_scope_info_map());
        self.numeric_data.construct_with_witness(witness, numeric_data);
        self.string_table.construct_with_witness(witness, string_table);
    }

    #[inline]
    pub unsafe fn numeric_data(&self) -> Tagged<ByteArray> { self.numeric_data.load() }

    #[inline]
    pub unsafe fn string_table(&self) -> Tagged<FixedArray> { self.string_table.load() }
}

impl CoverageInfo {
    /// CoverageInfo.
    #[inline]
    pub unsafe fn slot_count(&self) -> i32 { self.slot_count }

    #[inline]
    // DCHECK_GE(i, 0);
    // DCHECK_LT(i, slot_count());
    pub unsafe fn slots_start_source_position(&self, i: i32) -> i32 {
        self.slots().cast::<CoverageInfoSlot>().offset(i as isize).start_source_position
    }

    #[inline]
    // DCHECK_GE(i, 0);
    // DCHECK_LT(i, slot_count());
    pub unsafe fn slots_end_source_position(&self, i: i32) -> i32 {
        self.slots().cast::<CoverageInfoSlot>().offset(i as isize).end_source_position
    }

    #[inline]
    // DCHECK_GE(i, 0);
    // DCHECK_LT(i, slot_count());
    pub unsafe fn slots_block_count(&self, i: i32) -> i32 {
        self.slots().cast::<CoverageInfoSlot>().offset(i as isize).block_count
    }

    #[inline]
    pub unsafe fn set_slots_block_count(&self, i: i32, value: i32) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.slot_count());
        self.slots_mut().cast::<CoverageInfoSlot>().offset(i as isize).m().block_count = value;
    }
}

impl DebugInfo {
    /// DebugInfo can be detached from the SharedFunctionInfo iff it is empty.
    pub unsafe fn is_empty(&self) -> bool {
        self.flags(RELAXED_LOAD).to_value() == DebugInfoFlag::None as u32 && self.debugger_hints().to_value() == 0
    }

    // --- Break points ---
    // --------------------

    pub unsafe fn has_break_info(&self) -> bool { self.flags(RELAXED_LOAD).has_break_info() }

    /// Returns current debug execution mode. Debug execution mode defines by
    /// applied to bytecode patching. False for breakpoints, true for side effect
    /// checks.
    pub unsafe fn debug_execution_mode(&self) -> ExecutionMode {
        if self.flags(RELAXED_LOAD).debug_execution_mode() {
            ExecutionMode::SideEffects
        } else {
            ExecutionMode::Breakpoints
        }
    }

    pub unsafe fn set_debug_execution_mode(&self, value: ExecutionMode) {
        self.set_flags(
            self.flags(RELAXED_LOAD).with_debug_execution_mode(matches!(value, ExecutionMode::SideEffects)),
            RELAXED_STORE,
        );
    }

    pub unsafe fn clear_break_info(&self, isolate: Ptr<Isolate>) {
        if self.has_instrumented_bytecode_array() {
            // If the function is currently running on the stack, we need to update the
            // bytecode pointers on the stack so they point to the original
            // BytecodeArray before releasing that BytecodeArray from this DebugInfo.
            // Otherwise, it could be flushed and cause problems on resume. See v8:9067.
            {
                rt::local!(
                    redirect_visitor = RedirectActiveFunctions::construct(
                        isolate,
                        self.shared(),
                        RedirectActiveFunctionsMode::UseOriginalBytecode
                    )
                );
                redirect_visitor.visit_thread(isolate, isolate.thread_local_top_mut());
                isolate.thread_manager().iterate_archived_threads(redirect_visitor.cast());
            }
            SharedFunctionInfo::uninstall_debug_bytecode(self.shared(), isolate);
        }
        self.set_break_points(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let new_flags = self
            .flags(RELAXED_LOAD)
            .with_has_break_info(false)
            .with_prepared_for_debug_execution(false)
            .with_break_at_entry(false)
            .with_can_break_at_entry(false)
            .with_debug_execution_mode(false)
            .with_deoptimized_for_break_info(false);
        self.set_flags(new_flags, RELAXED_STORE);
    }

    /// Accessors to flag whether to break before entering the function.
    /// This is used to break for functions with no source, e.g. builtins.
    pub unsafe fn set_break_at_entry(&self) {
        rt::dcheck!(self.can_break_at_entry());
        self.set_flags(self.flags(RELAXED_LOAD).with_break_at_entry(true), RELAXED_STORE);
    }

    pub unsafe fn clear_break_at_entry(&self) {
        rt::dcheck!(self.can_break_at_entry());
        self.set_flags(self.flags(RELAXED_LOAD).with_break_at_entry(false), RELAXED_STORE);
    }

    pub unsafe fn break_at_entry(&self) -> bool { self.flags(RELAXED_LOAD).break_at_entry() }

    /// Returns whether we should be able to break before entering the function.
    /// This is true for functions with no source, e.g. builtins.
    pub unsafe fn can_break_at_entry(&self) -> bool { self.flags(RELAXED_LOAD).can_break_at_entry() }

    /// Check if there is a break point at a source position.
    /// Check if there is a break point at this source position.
    pub unsafe fn has_break_point(&self, isolate: Ptr<Isolate>, source_position: i32) -> bool {
        rt::dcheck!(self.has_break_info());
        // Get the break point info object for this code offset.
        let break_point_info = self.get_break_point_info(isolate, source_position);
        // If there is no break point info object or no break points in the break
        // point info object there is no break point at this code offset.
        if is_undefined_object(break_point_info) {
            return false;
        }
        cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(break_point_info).get_break_point_count(isolate) > 0
    }

    /// Get the break point info object for a source position.
    /// Get the break point info object for this source position.
    pub unsafe fn get_break_point_info(&self, isolate: Ptr<Isolate>, source_position: i32) -> TaggedObject {
        rt::dcheck!(self.has_break_info());
        let break_points_len = *Ptr::to(&mut self.break_points().ulength()).value_move();
        for i in 0..break_points_len {
            if !is_undefined_object(self.break_points().get(i)) {
                let break_point_info =
                    cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(self.break_points().get(i));
                if break_point_info.source_position() == source_position {
                    return TaggedObject::from_tagged_impl(break_point_info.base.base);
                }
            }
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
    }

    /// Attempt to clear a break point. Return true if successful.
    pub unsafe fn clear_break_point(
        isolate: Ptr<Isolate>,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        // DCHECK(debug_info->has_break_info());
        let break_points_len = *Ptr::to(&mut debug_info.break_points().ulength()).value_move();
        for i in 0..break_points_len {
            if is_undefined_object(debug_info.break_points().get(i)) {
                continue;
            }
            let break_point_info = <DirectHandle<BreakPointInfo>>::with_object(
                cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(debug_info.break_points().get(i)),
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
        isolate: Ptr<Isolate>,
        debug_info: DirectHandle<Self>,
        source_position: i32,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // DCHECK(debug_info->has_break_info());
        let break_point_info = DirectHandle::<Object, Handle<Object>>::with_object_object(
            debug_info.get_break_point_info(isolate, source_position),
            isolate,
        );
        if !is_undefined_object(break_point_info.deref_object()) {
            BreakPointInfo::set_break_point(
                isolate,
                cast::<BreakPointInfo, Object, _, _>(break_point_info),
                break_point,
            );
            return;
        }
        // Adding a new break point for a code offset which did not have any
        // break points before. Try to find a free slot.
        let mut index = optional_2::<u32>::new();
        let break_points_len = *Ptr::to(&mut debug_info.break_points().ulength()).value_move();
        let mut i: u32 = 0;
        while i < break_points_len {
            if is_undefined_object(debug_info.break_points().get(i)) {
                index = optional_2::from_value_2(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !index.to_bool() {
            // No free slot - extend break point info array.
            let old_break_points = <DirectHandle<FixedArray>>::with_object(debug_info.break_points(), isolate);
            let new_break_points = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                break_points_len.wrapping_add(Self::ESTIMATED_NOF_BREAK_POINTS_IN_FUNCTION as u32),
                AllocationType::Young,
                AllocationHint::new(),
            ));
            debug_info.set_break_points(new_break_points.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            for i in 0..break_points_len {
                new_break_points.set_value(i, old_break_points.get(i), DEFAULT_MODE);
            }
            index = optional_2::from_value_2(break_points_len);
        }
        // DCHECK(index.has_value());
        // Allocate new BreakPointInfo object and set the break point.
        let new_break_point_info = isolate.factory().new_break_point_info(source_position);
        BreakPointInfo::set_break_point(isolate, new_break_point_info, break_point);
        debug_info.break_points().set_value(
            *index.deref_mut(),
            TaggedObject::from_tagged_impl(new_break_point_info.deref().base.base),
            DEFAULT_MODE,
        );
    }

    /// Get the break point objects for a source position.
    pub unsafe fn get_break_points(
        &self,
        isolate: Ptr<Isolate>,
        source_position: i32,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::dcheck!(self.has_break_info());
        let break_point_info = self.get_break_point_info(isolate, source_position);
        if is_undefined_object(break_point_info) {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(break_point_info).break_points().base.base,
            ),
            isolate,
        )
    }

    /// Get the number of break points for this function.
    /// Get the total number of break points.
    pub unsafe fn get_break_point_count(&self, isolate: Ptr<Isolate>) -> u32 {
        rt::dcheck!(self.has_break_info());
        let mut count: u32 = 0;
        let break_points_len = *Ptr::to(&mut self.break_points().ulength()).value_move();
        for i in 0..break_points_len {
            if !is_undefined_object(self.break_points().get(i)) {
                let break_point_info =
                    cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(self.break_points().get(i));
                count = count.wrapping_add(break_point_info.get_break_point_count(isolate));
            }
        }
        count
    }

    /// Find the break point info holding this break point object.
    pub unsafe fn find_break_point_info(
        isolate: Ptr<Isolate>,
        debug_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(debug_info->has_break_info());
        let break_points_len = *Ptr::to(&mut debug_info.break_points().ulength()).value_move();
        for i in 0..break_points_len {
            if !is_undefined_object(debug_info.break_points().get(i)) {
                let break_point_info = <DirectHandle<BreakPointInfo>>::with_object(
                    cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(debug_info.break_points().get(i)),
                    isolate,
                );
                if BreakPointInfo::has_break_point(isolate, break_point_info, break_point) {
                    return DirectHandle::<Object, Handle<Object>>::from_direct_handle_break_point_info(
                        break_point_info,
                    );
                }
            }
        }
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value())
    }

    // --- Block Coverage ---
    // ----------------------

    pub unsafe fn has_coverage_info(&self) -> bool { self.flags(RELAXED_LOAD).has_coverage_info() }

    /// Clears all fields related to block coverage.
    pub unsafe fn clear_coverage_info(&self, isolate: Ptr<Isolate>) {
        if self.has_coverage_info() {
            self.set_coverage_info(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            let new_flags = self.flags(RELAXED_LOAD).with_has_coverage_info(false);
            self.set_flags(new_flags, RELAXED_STORE);
        }
    }

    pub unsafe fn get_side_effect_state(&self, isolate: Ptr<Isolate>) -> SideEffectState {
        if self.side_effect_state() == SideEffectState::NotComputed as i32 {
            let has_no_side_effect =
                DebugEvaluate::function_get_side_effect_state(isolate, direct_handle_tagged(self.shared(), isolate));
            self.set_side_effect_state(has_no_side_effect as i32);
        }
        SideEffectState::from_raw(self.side_effect_state() as u32)
    }
}

pub unsafe fn is_equal(break_point1: Tagged<BreakPoint>, break_point2: Tagged<BreakPoint>) -> bool {
    break_point1.id() == break_point2.id()
}

impl BreakPointInfo {
    /// Removes a break point.
    /// Remove the specified break point object.
    pub unsafe fn clear_break_point(
        isolate: Ptr<Isolate>,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there are no break points just ignore.
        if is_undefined(break_point_info.break_points().base) {
            return;
        }
        // If there is a single break point clear it if it is the same.
        if !is_fixed_array_heap_object(break_point_info.break_points().base) {
            if is_equal(
                cast::<BreakPoint, Union3<FixedArray, BreakPoint, Undefined>, _, _>(break_point_info.break_points()),
                break_point.deref(),
            ) {
                break_point_info.set_break_points(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        // If there are multiple break points shrink the array
        // DCHECK(is_fixed_array(break_point_info->break_points()));
        let old_array = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<FixedArray>>(
                break_point_info.break_points(),
            ),
            isolate,
        );
        let old_array_len = *Ptr::to(&mut old_array.ulength()).value_move();
        rt::dcheck!(old_array_len > 0);
        let new_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            old_array_len.wrapping_sub(1),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut found_count: u32 = 0;
        for i in 0..old_array_len {
            if is_equal(cast::<BreakPoint, Object, _, _>(old_array.get(i)), break_point.deref()) {
                rt::dcheck!(found_count == 0);
                found_count = found_count.wrapping_add(1);
            } else {
                new_array.set_value(i.wrapping_sub(found_count), old_array.get(i), DEFAULT_MODE);
            }
        }
        // If the break point was found in the list change it.
        if found_count > 0 {
            break_point_info
                .set_break_points(TaggedUnion::from_tagged(new_array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    /// Set a break point.
    /// Add the specified break point object.
    pub unsafe fn set_break_point(
        isolate: Ptr<Isolate>,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) {
        // If there was no break point objects before just set it.
        if is_undefined(break_point_info.break_points().base) {
            break_point_info.set_break_points(
                TaggedUnion::from_tagged(break_point.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // If there was one break point object before replace with array.
        if !is_fixed_array_heap_object(break_point_info.break_points().base) {
            if is_equal(
                cast::<BreakPoint, Union3<FixedArray, BreakPoint, Undefined>, _, _>(break_point_info.break_points()),
                break_point.deref(),
            ) {
                return;
            }
            let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                2,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            array.set_value(0, TaggedObject::from_tagged_impl(break_point_info.break_points().base.base), DEFAULT_MODE);
            array.set_value(1, TaggedObject::from_tagged_impl(break_point.deref().base.base), DEFAULT_MODE);
            break_point_info
                .set_break_points(TaggedUnion::from_tagged(array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        }
        // If there was more than one break point before extend array.
        let old_array = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<FixedArray>>(
                break_point_info.break_points(),
            ),
            isolate,
        );
        let old_array_len = *Ptr::to(&mut old_array.ulength()).value_move();
        let new_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            old_array_len.wrapping_add(1),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..old_array_len {
            // If the break point was there before just ignore.
            if is_equal(cast::<BreakPoint, Object, _, _>(old_array.get(i)), break_point.deref()) {
                return;
            }
            new_array.set_value(i, old_array.get(i), DEFAULT_MODE);
        }
        // Add the new break point.
        new_array.set_value(old_array_len, TaggedObject::from_tagged_impl(break_point.deref().base.base), DEFAULT_MODE);
        break_point_info
            .set_break_points(TaggedUnion::from_tagged(new_array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Check if break point info has this break point.
    pub unsafe fn has_break_point(
        isolate: Ptr<Isolate>,
        break_point_info: DirectHandle<Self>,
        break_point: DirectHandle<BreakPoint>,
    ) -> bool {
        // No break point.
        if is_undefined(break_point_info.break_points().base) {
            return false;
        }
        // Single break point.
        if !is_fixed_array_heap_object(break_point_info.break_points().base) {
            return is_equal(
                cast::<BreakPoint, Union3<FixedArray, BreakPoint, Undefined>, _, _>(break_point_info.break_points()),
                break_point.deref(),
            );
        }
        // Multiple break points.
        let array = cast::<FixedArray, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<FixedArray>>(
            break_point_info.break_points(),
        );
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        for i in 0..array_len {
            if is_equal(cast::<BreakPoint, Object, _, _>(array.get(i)), break_point.deref()) {
                return true;
            }
        }
        false
    }

    /// Check if break point info has break point with this id.
    pub unsafe fn get_break_point_by_id(
        isolate: Ptr<Isolate>,
        break_point_info: DirectHandle<Self>,
        breakpoint_id: i32,
    ) -> MaybeDirectHandle<BreakPoint> {
        // No break point.
        if is_undefined(break_point_info.break_points().base) {
            return MaybeDirectHandle::new();
        }
        // Single break point.
        if !is_fixed_array_heap_object(break_point_info.break_points().base) {
            let breakpoint = cast::<BreakPoint, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<BreakPoint>>(
                break_point_info.break_points(),
            );
            if breakpoint.id() == breakpoint_id {
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                    BreakPoint,
                    _,
                    Handle_2<BreakPoint>,
                >(breakpoint, isolate));
            }
        } else {
            // Multiple break points.
            let array = cast::<FixedArray, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<FixedArray>>(
                break_point_info.break_points(),
            );
            let array_len = *Ptr::to(&mut array.ulength()).value_move();
            for i in 0..array_len {
                let breakpoint = cast::<BreakPoint, Object, _, Tagged<BreakPoint>>(array.get(i));
                if breakpoint.id() == breakpoint_id {
                    return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                        BreakPoint,
                        _,
                        Handle_2<BreakPoint>,
                    >(breakpoint, isolate));
                }
            }
        }
        MaybeDirectHandle::new()
    }

    /// Get the number of break points for this code offset.
    /// Get the number of break points.
    pub unsafe fn get_break_point_count(&self, isolate: Ptr<Isolate>) -> u32 {
        // No break point.
        if is_undefined(self.break_points().base) {
            return 0;
        }
        // Single break point.
        if !is_fixed_array_heap_object(self.break_points().base) {
            return 1;
        }
        // Multiple break points.
        *Ptr::to(
            &mut cast::<FixedArray, Union3<FixedArray, BreakPoint, Undefined>, _, Tagged<FixedArray>>(
                self.break_points(),
            )
            .ulength(),
        )
        .value_move()
    }
}

impl CoverageInfo {
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, slots: Ptr<ZoneVector<SourceRange>>) {
        HeapObject::construct(self, witness.roots().coverage_info_map());
        self.m().slot_count = slots.size() as i32;
        for i in 0..self.slot_count {
            let range = *slots.index(i as usize);
            rt::new_at(
                self.slots_mut().cast::<CoverageInfoSlot>().offset(i as isize),
                CoverageInfoSlot {
                    start_source_position: range.start,
                    end_source_position: range.end,
                    block_count: 0,
                    padding: 0,
                },
            );
        }
    }

    pub unsafe fn reset_block_count(&self, slot_index: i32) { self.set_slots_block_count(slot_index, 0); }

    /// Print debug info.
    pub unsafe fn coverage_info_print(
        &self,
        os: Ptr<ostream>,
        mut function_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    ) {
        let _function_name = rt::guard(function_name.p());
        print_str(os, c"Coverage info (".p());
        if eq_unique_ptr_i8(function_name, Ptr::null()) {
            print_str(os, c"{unknown}".p());
        } else if rt::strlen(function_name.get()) > 0 {
            print_str(os, function_name.get());
        } else {
            print_str(os, c"{anonymous}".p());
        }
        print_str(os, c"):".p()).shl(Some(endl_plain));
        let mut i: i32 = 0;
        while i < self.slot_count() {
            print_str(
                print_str(print_str(os, c"{".p()).shl_i32(self.slots_start_source_position(i)), c",".p())
                    .shl_i32(self.slots_end_source_position(i)),
                c"}".p(),
            )
            .shl(Some(endl_plain));
            i += 1;
        }
    }
}

impl StackFrameInfo {
    pub unsafe fn get_source_position(info: DirectHandle<Self>) -> i32 {
        if is_script_heap_object(info.shared_or_script().base) {
            return info.bytecode_offset_or_source_position();
        }
        let isolate = Isolate::Current();
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(
            cast::<SharedFunctionInfo, Union<SharedFunctionInfo, Script>, _, Tagged<SharedFunctionInfo>>(
                info.shared_or_script(),
            ),
            isolate,
        );
        SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
        let source_position =
            shared.abstract_code(isolate).source_position(isolate, info.bytecode_offset_or_source_position());
        info.set_shared_or_script(
            TaggedUnion::from_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        info.set_bytecode_offset_or_source_position(source_position);
        source_position
    }
}

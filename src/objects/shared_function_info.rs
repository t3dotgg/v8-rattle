// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/shared-function-info-inl.h, src/objects/shared-function-info.cc, src/objects/shared-function-info.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicSharedFunctionInfoFlags, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::function_7;
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::optional::{OptionalExceptionScope, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12,
    BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24,
    BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29,
    BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BitField,
};
use crate::src::base::logging::{check, fatal, unreachable, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{
    AllowAllocation, ClearRecordedSlots, CreateSourcePositions, InvalidateExternalPointerSlots,
    InvalidateRecordedSlots, SafeHeapObjectSize,
};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler;
use crate::src::codegen::bailout_reason::{
    BailoutReason, get_bailout_reason, is_terminal_bailout_reason, is_terminal_bailout_reason_for_maglev,
    is_terminal_bailout_reason_for_turbofan,
};
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler, CreateAndSetUncompiledData};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, BYTE_SIZE, CachedTieringDecision, FUNCTION_LITERAL_ID_TOP_LEVEL,
    HeapObjectReferenceType, INVALID_INFO_ID, LANGUAGE_MODE_SIZE, LanguageMode, MAX_UINT16, MAX_UINT8,
    NO_SOURCE_POSITION, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
    ShouldThrow, TAGGED_SIZE, construct_language_mode, is_sloppy, is_strict, js_parameter_count,
    kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::compiler::operator::PrintOpcode;
use crate::src::copies::base::hashing::hash_combine;
use crate::src::copies::base::logging::cmp_eq_impl_code_kind;
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::code_events::Logger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    cast, is_2, sbx_cast, sbx_cast_union, trusted_cast, try_cast, try_cast_tagged, try_cast_tagged_union,
    unchecked_cast_union_3,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::function_kind::{
    FunctionKind, is_class_constructor, is_class_initializer_function, is_class_instance_initializer_function,
    is_default_constructor,
};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::{
    AllocationWitness, CastTraitsScopeInfo, HeapObject, is_bytecode_array, is_code, is_feedback_metadata,
    is_function_template_info, is_interpreter_data, is_scope_info, is_script_heap_object,
    is_shared_function_info_heap_object, is_string, is_uncompiled_data, is_uncompiled_data_with_preparse_data,
    is_uncompiled_data_without_preparse_data, is_wasm_capi_function_data, is_wasm_exported_function_data,
    is_wasm_function_data, is_wasm_resume_data,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, CastTraitsCode, CastTraitsInterpreterData, CastTraitsTrustedObject,
    CastTraitsUncompiledData, CastTraitsUncompiledDataWithPreparseData, Object, WriteBarrierMode, short_print,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{is_the_hole_tagged, is_undefined, is_undefined_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionInterpreterData, TaggedUnionString,
    make_weak,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{MaybeObject, Union, Union3, Union4};
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::{ReadMaybeEmptyTrustedPointerField, TrustedPointerField, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::SFI_TRUSTED_DATA_TRUSTED_POINTER_RANGE;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{passes_filter, print_f_io_file};
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_objects::{
    OnResume, WasmCapiFunctionData, WasmExportedFunction, WasmExportedFunctionData, WasmFunctionData,
    WasmInternalFunction, WasmResumeData, WasmTrustedInstanceData,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseData {
    pub base: HeapObject,
    pub data_length: i32,
    pub children_length: i32,
    pub flexible_array_member_data: [i8; 0],
}

impl PreparseData {
    #[inline]
    pub unsafe fn data_length(this: *const Self) -> i32 { (*this).data_length }

    #[inline]
    pub unsafe fn children_length(this: *const Self) -> i32 { (*this).children_length }

    #[inline]
    pub unsafe fn children_offset_in_data(data_length: i32) -> i32 {
        round_up_x_i32(data_length * BYTE_SIZE, TAGGED_SIZE as isize)
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut u8 { Self::data_and_children_mut(this) as *mut u8 }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { Self::data_and_children(this) as *const u8 }

    #[inline]
    pub unsafe fn children_mut(this: *mut Self) -> *mut TaggedMember<Self> {
        (Self::data_and_children_mut(this) as *mut i8)
            .offset(Self::children_offset_in_data(Self::data_length(this)) as isize) as *mut TaggedMember<Self>
    }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const TaggedMember<Self> {
        (Self::data_and_children(this) as *const i8)
            .offset(Self::children_offset_in_data(Self::data_length(this)) as isize)
            as *const TaggedMember<Self>
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data_and_children(this: *const Self) -> *const [i8; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn data_and_children_mut(this: *mut Self) -> *mut [i8; 0] { &raw mut (*this).flexible_array_member_data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledData {
    pub base: ExposedTrustedObject,
    pub inferred_name: TaggedMember<String>,
    pub start_position: i32,
    pub end_position: i32,
}

impl UncompiledData {
    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, value: i32) { (*this).start_position = value; }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, value: i32) { (*this).end_position = value; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseData {
    pub base: UncompiledData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseData {
    pub base: UncompiledData,
    pub preparse_data: TaggedMember<PreparseData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataWithJob {
    pub base: UncompiledDataWithoutPreparseData,
    pub job_bytes: [u8; 8],
}

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline(always)]
    pub unsafe fn job_value(&self) -> *mut usize { &raw const self.job_bytes as *mut usize }
}

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn job(this: *const Self) -> usize { (*this).job_value().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(this: *mut Self, value: usize) { (*this).job_value().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataAndJob {
    pub base: UncompiledDataWithPreparseData,
    pub job_bytes: [u8; 8],
}

impl UncompiledDataWithPreparseDataAndJob {
    #[inline(always)]
    pub unsafe fn job_value(&self) -> *mut usize { &raw const self.job_bytes as *mut usize }
}

impl UncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn job(this: *const Self) -> usize { (*this).job_value().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(this: *mut Self, value: usize) { (*this).job_value().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterData {
    pub base: ExposedTrustedObject,
    pub bytecode_array: TaggedMember<BytecodeArray, TrustedSpaceCompressionScheme>,
    pub interpreter_trampoline: TaggedMember<Code, TrustedSpaceCompressionScheme>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo {
    pub base: HeapObject,
    pub trusted_function_data: TrustedPointerMember<ExposedTrustedObject>,
    /// Set the function data to the "illegal" builtin by default. Ideally we'd use
    /// some sort of "uninitialized" marker here, but it's cheaper to use a valid
    /// builtin and avoid having to do uninitialized checks elsewhere.
    pub untrusted_function_data: TaggedMember<Object>,
    /// Set the name to the no-name sentinel, this can be updated later.
    pub name_or_scope_info: TaggedMember<Union3<Smi, String, ScopeInfo>>,
    pub outer_scope_info_or_feedback_metadata: TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
    pub script: TaggedMember<HeapObject>,
    pub length: u16,
    pub formal_parameter_count: u16,
    pub function_token_offset: u16,
    pub expected_nof_properties: u8,
    pub flags2: SharedFunctionInfoFlags2,
    /// All flags default to false or 0, except ConstructAsBuiltinBit just because
    /// we're using the Illegal builtin.
    pub flags: AtomicSharedFunctionInfoFlags,
    pub function_literal_id: atomic<i32, AtomicBaseTrue<i32>>,
    pub unique_id: i32,
    pub age: atomic<u16, AtomicBaseTrue<u16>>,
    pub feedback_slot: atomic<u16, AtomicBaseTrue<u16>>,
}
const _: () = assert!(
    SharedFunctionInfo::MAXIMUM_FUNCTION_TOKEN_OFFSET + 1 == SharedFunctionInfo::FUNCTION_TOKEN_OUT_OF_RANGE as i32
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFlags {
    pub base: BitFieldGroup<SharedFunctionInfoFlags, u32>,
}

impl SharedFunctionInfoFlags {
    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.base.get::<FunctionKind, 0, 5, { <BitField<FunctionKind, 0, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_0 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base.with::<FunctionKind, 0, 5, { <BitField<FunctionKind, 0, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool {
        self.base.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_strict(self, value: bool) -> Self {
        self.base.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_class_constructor(self) -> bool {
        self.base.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_class_constructor(self, value: bool) -> Self {
        self.base.with::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_10 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_map_index(self) -> u32 {
        self.base.get::<u32, 13, 5, { BitField::<u32, 13, 5, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_13 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_function_map_index(self, value: u32) -> Self {
        self.base.with_u32::<13, 5, { BitField::<u32, 13, 5, u32>::MASK_U32 }, { BitField::<u32, 13, 5, u32>::MAX }, { BIT_FIELD_SHIFT_13 }>(value)
    }

    #[inline]
    pub unsafe fn disabled_optimization_reason(self) -> BailoutReason {
        self.base.get::<BailoutReason, 18, 4, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_disabled_optimization_reason(self, value: BailoutReason) -> Self {
        self.base
            .with::<BailoutReason, 18, 4, { <BitField<BailoutReason, 18, 4>>::MASK_BAILOUT_REASON }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn construct_as_builtin(self) -> bool {
        self.base.get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_construct_as_builtin(self, value: bool) -> Self {
        self.base.with::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_23 }, 0, 0, 0>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFlags2 {
    pub base: BitFieldGroup<SharedFunctionInfoFlags2, u8>,
}

impl SharedFunctionInfoFlags2 {
    #[inline]
    pub unsafe fn cached_tiering_decision(self) -> CachedTieringDecision {
        self.base.get::<CachedTieringDecision, 4, 3, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_cached_tiering_decision(self, value: CachedTieringDecision) -> Self {
        self.base.with::<CachedTieringDecision, 4, 3, 0, 0, { BitField::<CachedTieringDecision, 4, 3, u8>::MASK_CACHED_TIERING_DECISION }, 0, 0>(value)
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BytecodeArrays {
    pub original_bytes: [u8; 8],
    pub active_bytes: [u8; 8],
}

impl BytecodeArrays {
    #[inline(always)]
    pub unsafe fn original(&self) -> *mut Tagged<BytecodeArray> {
        &raw const self.original_bytes as *mut Tagged<BytecodeArray>
    }

    #[inline(always)]
    pub unsafe fn active(&self) -> *mut Tagged<BytecodeArray> {
        &raw const self.active_bytes as *mut Tagged<BytecodeArray>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoClosure {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SharedFunctionInfoInlineability {
    /// Different reasons for not being inlineable:
    HasNoScript,
    NeedsBinaryCoverage,
    IsBuiltin,
    IsNotUserCode,
    HasNoBytecode,
    ExceedsBytecodeLimit,
    MayContainBreakPoints,
    HasOptimizationDisabled,
    /// Actually inlineable!
    IsInlineable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoScriptIterator {
    pub infos: Handle<WeakFixedArray>,
    pub index: u32,
}

impl SharedFunctionInfoFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl SharedFunctionInfoFlags2 {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::<Self, u8>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

impl SharedFunctionInfo {
    pub const NO_SHARED_NAME_SENTINEL: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const MAX_AGE: u16 = 65535;

    pub const TRUSTED_DATA_TRUSTED_POINTER_RANGE: CppHeapPointerTagRange = SFI_TRUSTED_DATA_TRUSTED_POINTER_RANGE;

    /// Constants.
    pub const MAXIMUM_FUNCTION_TOKEN_OFFSET: i32 = MAX_UINT16 - 1;

    pub const FUNCTION_TOKEN_OUT_OF_RANGE: u16 = 65535;
}

rt::forward!(SharedFunctionInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);
rt::forward!(SharedFunctionInfoFlags2 as New<u8>: new(p1: u8) -> Self = Self::from_u8);

impl SharedFunctionInfo {
    pub const END_OF_STRONG_FIELDS_OFFSET: i32 = (offset_of!(Self, script) as i32).wrapping_add(TAGGED_SIZE);

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoWrapper {
    pub base: TrustedObject,
    pub shared_info: TaggedMember<SharedFunctionInfo>,
}

impl SharedFunctionInfoWrapper {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

/// Printing support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceCodeOf {
    pub value: Tagged<SharedFunctionInfo>,
    pub max_length: i32,
}

impl SourceCodeOf {
    #[inline]
    pub unsafe fn new(v: Tagged<SharedFunctionInfo>, max: i32) -> Self { Self { value: v, max_length: max } }
}

/// IsCompiledScope enables a caller to check if a function is compiled, and
/// ensure it remains compiled (i.e., doesn't have it's bytecode flushed) while
/// the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCompiledScope {
    pub retain_code: MaybeHandle<HeapObject>,
    pub is_compiled: bool,
}

impl IsCompiledScope {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).retain_code = (*other).retain_code;
        (*this).is_compiled = (*other).is_compiled;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { retain_code: MaybeHandle::<HeapObject>::new(), is_compiled: false } }

    #[inline]
    pub unsafe fn is_compiled(self) -> bool { self.is_compiled }
}

/// IsBaselineCompiledScope enables a caller to check if a function is baseline
/// compiled, and ensure it remains compiled (i.e., doesn't have it's baseline
/// code flushed) while the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBaselineCompiledScope {
    pub retain_code: MaybeHandle<Code>,
    pub is_compiled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapBasicBlockProfilerData {
    pub base: HeapObject,
    pub block_ids: TaggedMember<ByteArray>,
    pub counts: TaggedMember<ByteArray>,
    pub branches: TaggedMember<ByteArray>,
    pub name: TaggedMember<String>,
    pub schedule: TaggedMember<String>,
    pub code: TaggedMember<String>,
    pub hash: TaggedMember<Smi>,
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

impl PreparseData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        data_length: i32,
        children_length: i32,
    ) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).preparse_data_map());
        (*this).data_length = data_length;
        (*this).children_length = children_length;
        memset_tagged_slot_base::<CompressedObjectSlot>(CompressedObjectSlot::from_tagged_impl(Self::children_mut(this) as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_read_only::<Null>(AllocationWitness::roots(witness).null_value()), children_length as usize);
        Self::clear_padding(this);
    }

    #[inline]
    pub unsafe fn size_for(data_length: i32, children_length: i32) -> i32 {
        Self::offset_of_data_start()
            .wrapping_add(Self::children_offset_in_data(data_length))
            .wrapping_add(children_length.wrapping_mul(size_of::<TaggedMember<Self>>() as i32))
    }

    #[inline]
    pub unsafe fn children_start_offset(this: *const Self) -> i32 {
        Self::offset_of_data_start().wrapping_add(Self::children_offset_in_data(Self::data_length(this)))
    }

    /// Clear uninitialized padding space.
    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        let data_end_offset = Self::data_length(this).wrapping_mul(size_of::<u8>() as i32);
        let padding_size = Self::children_offset_in_data(Self::data_length(this)).wrapping_sub(data_end_offset);
        if padding_size == 0 {
            return;
        }
        rt::memset(
            (Self::data_and_children_mut(this) as *mut i8).offset(data_end_offset as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8 { *Self::data(this).offset(index as isize) }

    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: i32, buffer: *const u8, length: i32) {
        rt::memcpy(
            Self::data_mut(this).offset(index as isize) as *mut rt::c_void,
            buffer as *const rt::c_void,
            length as usize,
        );
    }

    #[inline]
    pub unsafe fn get_child(this: *const Self, index: i32) -> Tagged<Self> {
        <TaggedMember<Self>>::relaxed_load::<Tagged<Self>>(Self::children(this).offset(index as isize))
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, index: i32, value: Tagged<Self>, mode: WriteBarrierMode) {
        <TaggedMember<Self>>::relaxed_store::<Tagged<Self>>(
            Self::children_mut(this).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> Tagged<String> { (*this).inferred_name.load() }

    #[inline]
    pub unsafe fn set_inferred_name(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).inferred_name, &raw mut (*this).base.base.base, value, mode);
    }
}

impl UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn preparse_data(this: *const Self) -> Tagged<PreparseData> { (*this).preparse_data.load() }

    #[inline]
    pub unsafe fn set_preparse_data(this: *mut Self, value: Tagged<PreparseData>, mode: WriteBarrierMode) {
        <TaggedMember<PreparseData>>::store(
            &raw mut (*this).preparse_data,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl InterpreterData {
    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> Tagged<BytecodeArray> { (*this).bytecode_array.load() }

    #[inline]
    pub unsafe fn set_bytecode_array(this: *mut Self, value: Tagged<BytecodeArray>, mode: WriteBarrierMode) {
        TaggedMember::<BytecodeArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).bytecode_array,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interpreter_trampoline(this: *const Self) -> Tagged<Code> { (*this).interpreter_trampoline.load() }

    #[inline]
    pub unsafe fn set_interpreter_trampoline(this: *mut Self, value: Tagged<Code>, mode: WriteBarrierMode) {
        TaggedMember::<Code, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).interpreter_trampoline,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl SharedFunctionInfo {
    /// [name_or_scope_info]: Function name string, NO_SHARED_NAME_SENTINEL or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn name_or_scope_info(this: *const Self, p1: AcquireLoadTag) -> TaggedUnionString {
        <TaggedMember<Union3<Smi, String, ScopeInfo>>>::acquire_load::<TaggedUnionString>(
            &raw const (*this).name_or_scope_info,
        )
    }

    /// [name_or_scope_info]: Function name string, NO_SHARED_NAME_SENTINEL or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn set_name_or_scope_info(
        this: *mut Self,
        value: TaggedUnionString,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<Smi, String, ScopeInfo>>>::release_store::<TaggedUnionString>(
            &raw mut (*this).name_or_scope_info,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn script_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> TaggedHeapObject {
        <TaggedMember<HeapObject>>::acquire_load::<TaggedHeapObject>(&raw const (*this).script)
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: TaggedHeapObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<HeapObject>>::release_store::<TaggedHeapObject>(
            &raw mut (*this).script,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Use `raw_script` if deserialization of this SharedFunctionInfo may still
    /// be in progress and thus the `script` field still equal to
    /// Smi::uninitialized_deserialization_value.
    #[inline]
    pub unsafe fn raw_script(this: *const Self, p1: AcquireLoadTag) -> TaggedObject {
        TaggedObject::from_tagged_impl(
            <TaggedMember<HeapObject>>::acquire_load::<TaggedHeapObject>(&raw const (*this).script).base,
        )
    }

    /// For the sandbox, the function's data is split across two fields, with the
    /// "trusted" part containing a trusted pointer and the regular/untrusted part
    /// containing a tagged pointer. In that case, code accessing the data field
    /// will first load the trusted data field. If that is empty (i.e.
    /// NULL_TRUSTED_POINTER_HANDLE), it will then load the regular field. With
    /// that, the only racy transition would be a tagged -> trusted transition
    /// (one thread may first read the empty trusted pointer, then another thread
    /// transitions to the trusted field, clearing the tagged field, and then the
    /// first thread continues to load the tagged field). As such, this transition
    /// is only allowed on the main thread. From a GC perspective, both fields
    /// always contain a valid value and so can be processed unconditionally.
    /// Only one of these two fields should be in use at any time and the other
    /// field should be cleared. As such, when setting these fields use
    /// set_trusted_data() and set_untrusted_data() which automatically clear the
    /// inactive field.
    /// TODO(chromium:1490564): try to merge these two fields back together, for
    /// example by moving all data objects into trusted space.
    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged<ExposedTrustedObject>, mode: WriteBarrierMode) {
        TrustedPointerMember::<ExposedTrustedObject>::release_store::<8, 13>(
            &raw mut (*this).trusted_function_data,
            this as *mut HeapObject,
            value,
            mode,
        );
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the untrusted data field. Using -1 here as cleared data
        // value allows has_builtin_id to become quite simple, as it can just check if
        // the untrusted data is a Smi containing a valid builtin ID.
        let cleared_untrusted_function_data_value: i32 = -1;
        const { assert!(u32::MAX >= crate::builtin_definitions::COUNT as u32) };
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).untrusted_function_data,
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(Smi::from_int(cleared_untrusted_function_data_value).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_untrusted_data(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).untrusted_function_data,
            this as *mut HeapObject,
            value,
            mode,
        );
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the trusted data field.
        TrustedPointerMember::<ExposedTrustedObject>::clear(
            &raw mut (*this).trusted_function_data,
            this as *mut HeapObject,
        );
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember::<ExposedTrustedObject>::is_empty(&raw const (*this).trusted_function_data)
    }

    /// Some code may encounter unreachable unusable objects and needs to skip
    /// over them without crashing.
    /// If we end up needing to check for this condition in many places, it might
    /// be easier to instead clear the trusted pointer of these SFIs as they are
    /// anyway unusable (and should always be unreachable as well).
    #[inline]
    pub unsafe fn has_unpublished_trusted_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        TrustedPointerMember::<ExposedTrustedObject>::is_unpublished(&raw const (*this).trusted_function_data, isolate)
    }

    /// Helper function for use when a specific data type is expected.
    #[inline]
    pub unsafe fn get_trusted_data_as<T: Copy>(this: *const Self, isolate: IsolateForSandbox) -> Tagged<T>
    where
        TrustedPointerField: ReadMaybeEmptyTrustedPointerField<T>,
    {
        cast::<Tagged<T>, Tagged<T>, T, T>(TrustedPointerField::read_trusted_pointer_field::<T>(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            offset_of!(Self, trusted_function_data),
            isolate,
            ACQUIRE_LOAD,
        ))
    }

    pub unsafe fn are_source_positions_available<IsolateT: Copy>(this: *const Self, isolate: *mut IsolateT) -> bool
    where
        Self: GetBytecodeArray<IsolateT>,
    {
        if V8_FLAGS.enable_lazy_source_positions.to_bool() {
            return !Self::has_bytecode_array(this)
                || BytecodeArray::has_source_position_table(
                    <Self as GetBytecodeArray<IsolateT>>::get_bytecode_array(this, isolate).arrow(),
                );
        }
        true
    }

    /// Initialize a SharedFunctionInfo from a parsed or preparsed function
    /// literal.
    pub unsafe fn init_from_function_literal<IsolateT: Copy>(
        isolate: *mut IsolateT,
        lit: *mut FunctionLiteral,
        is_toplevel: bool,
    ) where
        Self: CreateAndSetUncompiledData<IsolateT>,
    {
        let raw_sfi = FunctionLiteral::shared_function_info(lit).deref();
        // When adding fields here, make sure DeclarationScope::analyze_partially is
        // updated accordingly.
        Self::set_internal_formal_parameter_count(
            raw_sfi.arrow(),
            js_parameter_count(FunctionLiteral::parameter_count(lit)),
        );
        Self::set_function_token_position(
            raw_sfi.arrow(),
            FunctionLiteral::function_token_position(lit),
            FunctionLiteral::start_position(lit),
        );
        Self::set_syntax_kind(raw_sfi.arrow(), FunctionLiteral::syntax_kind(lit));
        Self::set_allows_lazy_compilation(raw_sfi.arrow(), FunctionLiteral::allows_lazy_compilation(lit));
        Self::set_language_mode(raw_sfi.arrow(), FunctionLiteral::language_mode(lit));
        // FunctionKind must have already been set.
        Self::set_requires_instance_members_initializer(
            raw_sfi.arrow(),
            FunctionLiteral::requires_instance_members_initializer(lit),
        );
        Self::set_class_scope_has_private_brand(raw_sfi.arrow(), FunctionLiteral::class_scope_has_private_brand(lit));
        Self::set_has_static_private_methods_or_accessors(
            raw_sfi.arrow(),
            FunctionLiteral::has_static_private_methods_or_accessors(lit),
        );
        Self::set_is_hoisted_in_context(
            raw_sfi.arrow(),
            Scope::is_hoisted_in_context(FunctionLiteral::scope(lit) as *const Scope),
        );
        Self::set_class_initializer_allows_await(
            raw_sfi.arrow(),
            DeclarationScope::class_initializer_allows_await(FunctionLiteral::scope(lit)),
        );
        Self::set_is_toplevel(raw_sfi.arrow(), is_toplevel);
        let outer_scope = Scope::get_outer_scope_with_context(FunctionLiteral::scope(lit) as *mut Scope);
        if !outer_scope.is_null() {
            Self::set_outer_scope_info(
                raw_sfi.arrow(),
                <TaggedUnion<Union<ScopeInfo, TheHole>>>::from_tagged::<ScopeInfo>(
                    Scope::scope_info(outer_scope).deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Self::set_private_name_lookup_skips_outer_class(
                raw_sfi.arrow(),
                Scope::private_name_lookup_skips_outer_class(FunctionLiteral::scope(lit) as *const Scope),
            );
        }
        if Scope::from_scope_info(FunctionLiteral::scope(lit) as *const Scope) {
            Self::set_scope_info(
                raw_sfi.arrow(),
                Scope::scope_info(FunctionLiteral::scope(lit) as *const Scope).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_length(raw_sfi.arrow(), FunctionLiteral::function_length(lit) as u16);
        // For lazy parsed functions, the following flags will be inaccurate since
        // we don't have the information yet. They're set later in
        // update_shared_function_flags_after_compilation (compiler.cc), when the
        // function is really parsed and compiled.
        if FunctionLiteral::should_eager_compile(lit) {
            Self::set_has_duplicate_parameters(raw_sfi.arrow(), FunctionLiteral::has_duplicate_parameters(lit));
            Self::update_and_finalize_expected_nof_properties_from_estimate(raw_sfi.arrow(), lit);
            // If we're about to eager compile, we'll have the function literal
            // available, so there's no need to wastefully allocate an uncompiled
            // data.
            return;
        }
        Self::update_expected_nof_properties_from_estimate(raw_sfi.arrow(), lit);
        <Self as CreateAndSetUncompiledData<IsolateT>>::create_and_set_uncompiled_data(isolate, lit);
    }

    #[inline]
    pub unsafe fn get_untrusted_data(this: *const Self) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).untrusted_function_data)
    }

    /// TODO(jgruber): Remove these overloads and pass the ACQUIRE_LOAD tag
    /// explicitly.
    #[inline]
    pub unsafe fn script(this: *const Self) -> TaggedHeapObject {
        Self::script_with_acquire_load_tag(this, ACQUIRE_LOAD)
    }

    #[inline]
    pub unsafe fn has_script(this: *const Self, tag: AcquireLoadTag) -> bool {
        is_script_heap_object(Self::script_with_acquire_load_tag(this, tag))
    }

    #[inline]
    pub unsafe fn outer_scope_info_or_feedback_metadata(
        this: *const Self,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        (*this).outer_scope_info_or_feedback_metadata.load_2()
    }

    #[inline]
    pub unsafe fn set_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::store_heap_object_ptr(
            &raw mut (*this).outer_scope_info_or_feedback_metadata,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [outer scope info | feedback metadata] Shared storage for outer scope info
    /// (on uncompiled functions) and feedback metadata (on compiled functions).
    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata(
        this: *const Self,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        Self::outer_scope_info_or_feedback_metadata(this)
    }

    /// [outer scope info | feedback metadata] Shared storage for outer scope info
    /// (on uncompiled functions) and feedback metadata (on compiled functions).
    #[inline]
    pub unsafe fn set_raw_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        mode: WriteBarrierMode,
    ) {
        Self::set_outer_scope_info_or_feedback_metadata(this, value, mode);
    }

    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::acquire_load::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        >(&raw const (*this).outer_scope_info_or_feedback_metadata)
    }

    /// Primitive header accessors.
    #[inline]
    pub unsafe fn length(this: *const Self) -> u16 { (*this).length }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u16) { (*this).length = value; }

    #[inline]
    pub unsafe fn formal_parameter_count(this: *const Self) -> u16 { (*this).formal_parameter_count }

    #[inline]
    pub unsafe fn set_formal_parameter_count(this: *mut Self, value: u16) { (*this).formal_parameter_count = value; }

    #[inline]
    pub unsafe fn function_token_offset(this: *const Self) -> u16 { (*this).function_token_offset }

    #[inline]
    pub unsafe fn set_function_token_offset(this: *mut Self, value: u16) { (*this).function_token_offset = value; }

    #[inline]
    pub unsafe fn expected_nof_properties(this: *const Self) -> u8 { (*this).expected_nof_properties }

    #[inline]
    pub unsafe fn set_expected_nof_properties(this: *mut Self, value: u8) { (*this).expected_nof_properties = value; }

    #[inline]
    pub unsafe fn unique_id(this: *const Self) -> i32 { (*this).unique_id }

    #[inline]
    pub unsafe fn set_unique_id(this: *mut Self, value: i32) { (*this).unique_id = value; }

    #[inline]
    pub unsafe fn feedback_slot(this: *const Self) -> u16 {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*this).feedback_slot.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_feedback_slot(this: *mut Self, value: u16) {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::store(
            &raw mut (*this).feedback_slot.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn internal_formal_parameter_count_with_receiver(this: *const Self) -> u16 {
        let param_count = Self::formal_parameter_count(this);
        param_count
    }

    #[inline]
    pub unsafe fn is_sloppy_normal_js_function(this: *const Self) -> bool {
        // TODO(dcarney): Fix the empty scope and push this down into
        //                ScopeInfo::is_sloppy_normal_js_function.
        matches!(Self::kind(this), FunctionKind::NormalFunction) && is_sloppy(Self::language_mode(this))
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(this: *const Self) -> u32 {
        ScopeInfo::unused_parameter_bits(Self::scope_info_with_tag(this, ACQUIRE_LOAD).arrow())
    }

    #[inline]
    pub unsafe fn can_only_access_fixed_formal_parameters(this: *const Self) -> bool {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut info)
        {
            return ScopeInfo::can_only_access_fixed_formal_parameters(info.arrow());
        }
        false
    }

    #[inline]
    pub unsafe fn internal_formal_parameter_count_without_receiver(this: *const Self) -> u16 {
        let param_count = Self::formal_parameter_count(this);
        if param_count == kDontAdaptArgumentsSentinel {
            return param_count;
        }
        param_count.wrapping_sub(kJSArgcReceiverSlots as u16)
    }

    /// [internal formal parameter count]: The declared number of parameters.
    /// For subclass constructors, also includes new.target.
    ///
    /// NOTE: SharedFunctionInfo objects are located inside the sandbox, so an
    /// attacker able to corrupt in-sandbox memory can change this field
    /// arbitrarily. As such, it is not safe to use this field for invoking a
    /// JSFunction or computing the size of stack frames (or similar use-cases
    /// that involve accessing out-of-sandbox memory such as the stack). Instead,
    /// for such purposes, a trusted parameter count must be used, the source of
    /// which depends on the concrete use case. For example, a (trusted) parameter
    /// count can be obtained from a BytecodeArray (e.g. for interpreting
    /// bytecode), a Code object (e.g. for deoptimizing optimized code), or the
    /// JSDispatchTable (e.g. for invoking a JSFunction).
    #[inline]
    pub unsafe fn set_internal_formal_parameter_count(this: *mut Self, value: i32) {
        Self::set_formal_parameter_count(this, value as u16);
    }

    /// The offset of the 'function' token in the script source relative to the
    /// start position. Can return FUNCTION_TOKEN_OUT_OF_RANGE if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn raw_function_token_offset(this: *const Self) -> u16 { Self::function_token_offset(this) }

    /// The offset of the 'function' token in the script source relative to the
    /// start position. Can return FUNCTION_TOKEN_OUT_OF_RANGE if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn set_raw_function_token_offset(this: *mut Self, value: u16) {
        Self::set_function_token_offset(this, value);
    }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> SharedFunctionInfoFlags {
        __atomic_base::<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>::load(
            &raw const (*this).flags.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SharedFunctionInfoFlags, p2: RelaxedStoreTag) {
        __atomic_base::<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>::store(
            &raw mut (*this).flags.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).function_literal_id.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, value: i32, p2: RelaxedStoreTag) {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::store(
            &raw mut (*this).function_literal_id.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// For ease of use of the BITFIELD macro.
    #[inline]
    pub unsafe fn relaxed_flags(this: *const Self) -> SharedFunctionInfoFlags { Self::flags(this, RELAXED_LOAD) }

    #[inline]
    pub unsafe fn set_relaxed_flags(this: *mut Self, flags: SharedFunctionInfoFlags) {
        Self::set_flags(this, flags, RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn flags2(this: *const Self) -> SharedFunctionInfoFlags2 { (*this).flags2 }

    #[inline]
    pub unsafe fn set_flags2(this: *mut Self, value: SharedFunctionInfoFlags2) { (*this).flags2 = value; }

    /// Returns true if the function has shared name.
    #[inline]
    pub unsafe fn has_shared_name(this: *const Self) -> bool {
        let value = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(value) {
            return ScopeInfo::has_shared_function_name(
                cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(value).arrow(),
            );
        }
        value.base.ne(Self::NO_SHARED_NAME_SENTINEL.base)
    }

    /// [name]: Returns shared name if it exists or an empty string otherwise.
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<String> {
        if !Self::has_shared_name(this) {
            return <Tagged<String>>::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        let value = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(value) {
            if ScopeInfo::has_function_name(cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(value).arrow()) {
                return cast::<TaggedUnion<Union<Smi, String>, TaggedObject>, Tagged<String>, String, Union<Smi, String>>(
                    ScopeInfo::function_name(cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(value).arrow()),
                );
            }
            return <Tagged<String>>::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        cast::<TaggedObject, Tagged<String>, String, Object>(value)
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: Tagged<String>) {
        let maybe_scope_info = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            ScopeInfo::set_function_name(
                cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(maybe_scope_info).arrow(),
                TaggedUnion::<Union<Smi, String>, TaggedObject>::from_tagged::<String>(name),
            );
        } else {
            Self::set_name_or_scope_info(
                this,
                TaggedUnionString::from_tagged::<String>(name),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::update_function_map_index(this);
    }

    #[inline]
    pub unsafe fn needs_script_context(this: *const Self) -> bool {
        if !Self::is_toplevel(this) {
            return false;
        }
        let info = Self::scope_info_with_tag(this, ACQUIRE_LOAD);
        ScopeInfo::is_script_scope(info.arrow()) && ScopeInfo::context_local_count(info.arrow()) > 0
    }

    /// Get the abstract code associated with the function, which will either be
    /// a Code object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code(this: *mut Self, isolate: *mut Isolate) -> Tagged<AbstractCode> {
        // TODO(v8:11429): Decide if this return bytecode or baseline code, when the
        // latter is present.
        if Self::has_bytecode_array(this) {
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                Self::get_bytecode_array_isolate(this, isolate),
            )
        } else {
            cast::<Tagged<Code>, Tagged<AbstractCode>, AbstractCode, Code>(Self::get_code(this, isolate))
        }
    }

    /// The position of the 'function' token in the script source. Can return
    /// NO_SOURCE_POSITION if raw_function_token_offset() returns
    /// FUNCTION_TOKEN_OUT_OF_RANGE.
    #[inline]
    pub unsafe fn function_token_position(this: *const Self) -> i32 {
        let offset = Self::raw_function_token_offset(this) as i32;
        if offset == Self::FUNCTION_TOKEN_OUT_OF_RANGE as i32 {
            NO_SOURCE_POSITION
        } else {
            Self::start_position(this).wrapping_sub(offset)
        }
    }
}

pub trait GetBytecodeArray<IsolateT>: Sized {
    unsafe fn get_bytecode_array(this: *const SharedFunctionInfo, isolate: *mut IsolateT) -> Tagged<BytecodeArray>;
}

impl SharedFunctionInfo {
    /// Returns the first value that applies (see enum definition for the order).
    pub unsafe fn get_inlineability_isolate(
        this: *const Self,
        code_kind: CodeKind,
        isolate: *mut Isolate,
    ) -> SharedFunctionInfoInlineability {
        if !is_script_heap_object(Self::script(this)) {
            return SharedFunctionInfoInlineability::HasNoScript;
        }
        if Isolate::is_precise_binary_code_coverage(isolate) && !Self::has_reported_binary_coverage(this) {
            // We may miss invocations if this function is inlined.
            return SharedFunctionInfoInlineability::NeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if Self::has_builtin_id(this) {
            return SharedFunctionInfoInlineability::IsBuiltin;
        }
        if !Self::is_user_java_script(this) {
            return SharedFunctionInfoInlineability::IsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !Self::has_bytecode_array(this) {
            return SharedFunctionInfoInlineability::HasNoBytecode;
        }
        if BytecodeArray::length(Self::get_bytecode_array_isolate(this, isolate).arrow())
            > V8_FLAGS.max_inlined_bytecode_size.to_i32()
        {
            return SharedFunctionInfoInlineability::ExceedsBytecodeLimit;
        }
        if Self::has_break_info(this, Isolate::get_main_thread_isolate_unsafe(isolate)) {
            return SharedFunctionInfoInlineability::MayContainBreakPoints;
        }
        if Self::optimization_disabled(this, code_kind) {
            return SharedFunctionInfoInlineability::HasOptimizationDisabled;
        }
        SharedFunctionInfoInlineability::IsInlineable
    }

    pub unsafe fn get_inlineability_local_isolate(
        this: *const Self,
        code_kind: CodeKind,
        isolate: *mut LocalIsolate,
    ) -> SharedFunctionInfoInlineability {
        if !is_script_heap_object(Self::script(this)) {
            return SharedFunctionInfoInlineability::HasNoScript;
        }
        if LocalIsolate::is_precise_binary_code_coverage(isolate) && !Self::has_reported_binary_coverage(this) {
            // We may miss invocations if this function is inlined.
            return SharedFunctionInfoInlineability::NeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if Self::has_builtin_id(this) {
            return SharedFunctionInfoInlineability::IsBuiltin;
        }
        if !Self::is_user_java_script(this) {
            return SharedFunctionInfoInlineability::IsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !Self::has_bytecode_array(this) {
            return SharedFunctionInfoInlineability::HasNoBytecode;
        }
        if BytecodeArray::length(Self::get_bytecode_array_local_isolate(this, isolate).arrow())
            > V8_FLAGS.max_inlined_bytecode_size.to_i32()
        {
            return SharedFunctionInfoInlineability::ExceedsBytecodeLimit;
        }
        {
            rt::object!(
                mutex_guard =
                    MutexGuardIfOffThread::construct(LocalIsolate::shared_function_info_access(isolate), isolate)
            );
            if Self::has_break_info(this, LocalIsolate::get_main_thread_isolate_unsafe(isolate)) {
                return SharedFunctionInfoInlineability::MayContainBreakPoints;
            }
        }
        if Self::optimization_disabled(this, code_kind) {
            return SharedFunctionInfoInlineability::HasOptimizationDisabled;
        }
        SharedFunctionInfoInlineability::IsInlineable
    }

    /// True if the outer class scope contains a private brand for
    /// private instance methods.
    #[inline]
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        Self::flags2(this).base.get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        Self::set_flags2(
            this,
            Self::flags2(this)
                .base
                .with::<bool, 0, 1, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(this: *const Self) -> bool {
        Self::flags2(this).base.get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) {
        Self::set_flags2(
            this,
            Self::flags2(this)
                .base
                .with::<bool, 1, 1, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_sparkplug_compiling(this: *const Self) -> bool {
        Self::flags2(this).base.get::<bool, 2, 1, 0, 0, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_sparkplug_compiling(this: *mut Self, value: bool) {
        Self::set_flags2(
            this,
            Self::flags2(this)
                .base
                .with::<bool, 2, 1, 0, { BIT_FIELD_SHIFT_2 }, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn maglev_compilation_failed(this: *const Self) -> bool {
        Self::flags2(this).base.get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_maglev_compilation_failed(this: *mut Self, value: bool) {
        Self::set_flags2(
            this,
            Self::flags2(this)
                .base
                .with::<bool, 3, 1, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn function_context_independent_compiled(this: *const Self) -> bool {
        Self::flags2(this).base.get::<bool, 7, 1, 0, 0, { BitField::<bool, 7, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_function_context_independent_compiled(this: *mut Self, value: bool) {
        Self::set_flags2(
            this,
            Self::flags2(this)
                .base
                .with::<bool, 7, 1, 0, { BIT_FIELD_SHIFT_7 }, { BitField::<bool, 7, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// How the function appears in source text.
    #[inline]
    pub unsafe fn set_syntax_kind(this: *mut Self, value: FunctionSyntaxKind) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with::<FunctionSyntaxKind, 7, 3, { <BitField<FunctionSyntaxKind, 7, 3>>::MASK_FUNCTION_SYNTAX_KIND }, 0, 0, 0, 0>(value));
    }

    #[inline]
    pub unsafe fn syntax_kind(this: *const Self) -> FunctionSyntaxKind {
        Self::relaxed_flags(this).base.get::<FunctionSyntaxKind, 7, 3, 0, 0, 0, 0>()
    }

    /// Indicates if this function can be lazy compiled.
    #[inline]
    pub unsafe fn allows_lazy_compilation(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 12, 1, { <BitField<bool, 12, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_allows_lazy_compilation(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 12, 1, { <BitField<bool, 12, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_12 }, 0, 0, 0>(value),
        );
    }

    /// True if the function has any duplicated parameter names.
    #[inline]
    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_duplicate_parameters(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_11 }, 0, 0, 0>(value),
        );
    }

    /// Indicates whether the function is a native function.
    /// These needs special treatment in .call and .apply since
    /// null passed as the receiver should not be translated to the
    /// global object.
    #[inline]
    pub unsafe fn native(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_native(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value),
        );
    }

    /// This class constructor needs to call out to an instance fields
    /// initializer. This flag is set when creating the
    /// SharedFunctionInfo as a reminder to emit the initializer call
    /// when generating code later.
    #[inline]
    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_22 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that the function was created by the Function function.
    /// Though it's anonymous, toString should treat it as if it had the name
    /// "anonymous".  We don't set the name itself so that the system does not
    /// see a binding for it.
    #[inline]
    pub unsafe fn name_should_print_as_anonymous(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_name_should_print_as_anonymous(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_24 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that the function has been reported for binary code coverage.
    #[inline]
    pub unsafe fn has_reported_binary_coverage(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_reported_binary_coverage(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_25 }, 0, 0, 0>(value),
        );
    }

    /// Is this function a top-level function (scripts, evals).
    #[inline]
    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_toplevel(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_26 }, 0, 0, 0>(value),
        );
    }

    /// [properties_are_final]: This bit is used to track if we have finished
    /// parsing its properties. The properties final bit is only used by
    /// class constructors to handle lazily parsed properties.
    #[inline]
    pub unsafe fn properties_are_final(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_properties_are_final(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_27 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that the private name lookups inside the function skips the
    /// closest outer class scope.
    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_28 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that the function is a hoisted-in-context declaration.
    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_29 }, 0, 0, 0>(value),
        );
    }

    /// Indicates that a class initializer's enclosing scope allowed await.
    #[inline]
    pub unsafe fn class_initializer_allows_await(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .with::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_30 }, 0, 0, 0>(value),
        );
    }

    /// Indicates whether optimizations have been disabled for this shared function
    /// info. If we cannot optimize the function we disable optimization to avoid
    /// spending time attempting to optimize it again.
    #[inline]
    pub unsafe fn optimization_disabled(this: *const Self, kind: CodeKind) -> bool {
        match kind {
            CodeKind::MAGLEV => is_terminal_bailout_reason_for_maglev(Self::disabled_optimization_reason(this)),
            CodeKind::TURBOFAN_JS => is_terminal_bailout_reason_for_turbofan(Self::disabled_optimization_reason(this)),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn all_optimization_disabled(this: *const Self) -> bool {
        is_terminal_bailout_reason(Self::disabled_optimization_reason(this))
    }

    /// The reason why optimization was disabled.
    #[inline]
    pub unsafe fn disabled_optimization_reason(this: *const Self) -> BailoutReason {
        Self::flags(this, RELAXED_LOAD).disabled_optimization_reason()
    }

    /// Indicates the language mode.
    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        construct_language_mode(Self::flags(this, RELAXED_LOAD).is_strict())
    }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, language_mode: LanguageMode) {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        // We only allow language mode transitions that set the same language mode
        // again or go up in the chain:
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_is_strict(is_strict(language_mode)), RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind { Self::flags(this, RELAXED_LOAD).function_kind() }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: FunctionKind) {
        Self::set_flags(
            this,
            Self::flags(this, RELAXED_LOAD)
                .with_function_kind(kind)
                .with_is_class_constructor(is_class_constructor(kind)),
            RELAXED_STORE,
        );
        Self::update_function_map_index(this);
    }

    /// Indicates whether the source is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(this: *const Self) -> bool {
        matches!(Self::syntax_kind(this), FunctionSyntaxKind::Wrapped)
    }

    #[inline]
    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        Self::flags(this, RELAXED_LOAD).construct_as_builtin()
    }

    /// Determines and sets the ConstructAsBuiltinBit in |flags|, based on the
    /// |function_data|. Must be called when creating the SFI after other fields
    /// are initialized. The ConstructAsBuiltinBit determines whether
    /// JSBuiltinsConstructStub or JSConstructStubGeneric should be called to
    /// construct this function.
    #[inline]
    pub unsafe fn calculate_construct_as_builtin(this: *mut Self) {
        let mut uses_builtins_construct_stub = false;
        if Self::has_builtin_id(this) {
            let id = Self::builtin_id(this);
            if id != builtin::CompileLazy && id != builtin::WasmMethodWrapper && id != builtin::EmptyFunction {
                uses_builtins_construct_stub = true;
            }
        } else if Self::is_api_function(this) {
            uses_builtins_construct_stub = true;
        }
        Self::set_flags(
            this,
            Self::flags(this, RELAXED_LOAD).with_construct_as_builtin(uses_builtins_construct_stub),
            RELAXED_STORE,
        );
    }

    #[inline]
    pub unsafe fn age(this: *const Self) -> u16 {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(&raw const (*this).age.base.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_age(this: *mut Self, value: u16) {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::store(
            &raw mut (*this).age.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Replaces the current age with a new value if the current value matches the
    /// one expected. Returns the value before this operation.
    #[inline]
    pub unsafe fn compare_exchange_age(this: *mut Self, mut expected_age: u16, new_age: u16) -> u16 {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::compare_exchange_strong(
            &raw mut (*this).age.base.base,
            &raw mut expected_age,
            new_age,
            MEMORY_ORDER_RELAXED,
        );
        expected_age
    }

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        // Note: Must be kept in sync with the FastNewClosure builtin.
        let index =
            Context::FIRST_FUNCTION_MAP_INDEX.wrapping_add(Self::flags(this, RELAXED_LOAD).function_map_index() as i32);
        index
    }

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn set_function_map_index(this: *mut Self, mut index: i32) {
        index = index.wrapping_sub(Context::FIRST_FUNCTION_MAP_INDEX);
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_function_map_index(index as u32), RELAXED_STORE);
    }

    /// Recalculates the |map_index| value after modifications of this shared info.
    #[inline]
    pub unsafe fn update_function_map_index(this: *mut Self) {
        let map_index = Context::function_map_index(Self::kind(this), Self::has_shared_name(this));
        Self::set_function_map_index(this, map_index);
    }

    /// Set the formal parameter count so the function code will be
    /// called without using argument adaptor frames.
    #[inline]
    pub unsafe fn dont_adapt_arguments(this: *mut Self) {
        // TODO(leszeks): Revise this DCHECK now that the code field is gone.
        if Self::has_builtin_id(this) {
            let builtin = Self::builtin_id(this);
            if Builtins::KindOf(builtin) == Builtins::TFJ {
                let formal_parameter_count = Builtins::GetStackParameterCount(builtin);
                // If we have `kDontAdaptArgumentsSentinel` or no arguments, then we are
                // good. Otherwise this is a mismatch.
                if formal_parameter_count != kDontAdaptArgumentsSentinel as i32
                    && formal_parameter_count != js_parameter_count(0)
                {
                    v8_fatal(
                        c"Conflicting argument adaptation configuration (SFI vs call descriptor) for builtin: %s (%d)"
                            .as_ptr(),
                        rt::va!(Builtins::name(builtin), builtin),
                    );
                }
            }
        }
        Self::set_formal_parameter_count(this, kDontAdaptArgumentsSentinel);
    }

    #[inline]
    pub unsafe fn has_scope_info(this: *const Self) -> bool { Self::has_scope_info_with_tag(this, ACQUIRE_LOAD) }

    #[inline]
    pub unsafe fn has_scope_info_with_tag(this: *const Self, tag: AcquireLoadTag) -> bool {
        is_scope_info(Self::name_or_scope_info(this, tag).base)
    }

    #[inline]
    pub unsafe fn scope_info_with_tag(this: *const Self, tag: AcquireLoadTag) -> Tagged<ScopeInfo> {
        let maybe_scope_info = Self::name_or_scope_info(this, tag).base;
        if is_scope_info(maybe_scope_info) {
            return cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(maybe_scope_info);
        }
        <Tagged<ScopeInfo>>::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    /// Deprecated, use the ACQUIRE version instead.
    #[inline]
    pub unsafe fn scope_info(this: *const Self) -> Tagged<ScopeInfo> { Self::scope_info_with_tag(this, ACQUIRE_LOAD) }

    #[inline]
    pub unsafe fn set_scope_info(this: *mut Self, scope_info: Tagged<ScopeInfo>, mode: WriteBarrierMode) {
        // Move the existing name onto the ScopeInfo.
        let name_or_scope_info = Self::name_or_scope_info(this, ACQUIRE_LOAD);
        let name: TaggedUnion<Union<Smi, String>, TaggedObject> = if is_scope_info(name_or_scope_info.base) {
            ScopeInfo::function_name(
                cast::<TaggedUnionString, Tagged<ScopeInfo>, ScopeInfo, Union3<Smi, String, ScopeInfo>>(
                    name_or_scope_info,
                )
                .arrow(),
            )
        } else {
            cast::<
                TaggedUnionString,
                TaggedUnion<Union<Smi, String>, TaggedObject>,
                Union<Smi, String>,
                Union3<Smi, String, ScopeInfo>,
            >(name_or_scope_info)
        };
        // ScopeInfo can get promoted to read-only space. Now that we reuse them after
        // flushing bytecode, we'll actually reinstall read-only scopeinfos on
        // SharedFunctionInfos if they required a context. The read-only scopeinfos
        // should already be fully initialized though, and hence will already have the
        // right function_name (and InferredName if relevant).
        if ScopeInfo::function_name(scope_info.arrow()).base.base.ne(name.base.base) {
            ScopeInfo::set_function_name(scope_info.arrow(), name);
        }
        if Self::has_inferred_name(this)
            && String::length(Self::inferred_name(this).arrow()) != 0
            && ScopeInfo::inferred_function_name_2(scope_info.arrow()).base.ne(Self::inferred_name(this).base.base)
        {
            ScopeInfo::set_inferred_function_name(scope_info.arrow(), Self::inferred_name(this));
        }
        Self::set_name_or_scope_info(
            this,
            TaggedUnionString::from_tagged::<ScopeInfo>(scope_info),
            RELEASE_STORE,
            mode,
        );
    }

    /// Set scope_info without moving the existing name onto the ScopeInfo.
    #[inline]
    pub unsafe fn set_raw_scope_info(this: *mut Self, scope_info: Tagged<ScopeInfo>, mode: WriteBarrierMode) {
        <TaggedMember<Union3<Smi, String, ScopeInfo>>>::store_heap_object_ptr_2(
            &raw mut (*this).name_or_scope_info,
            this as *mut HeapObject,
            TaggedUnionString::from_tagged::<ScopeInfo>(scope_info),
            mode,
        );
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> TaggedUnion<Union<ScopeInfo, TheHole>> {
        cast::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
            TaggedUnion<Union<ScopeInfo, TheHole>>,
            Union<ScopeInfo, TheHole>,
            Union3<ScopeInfo, FeedbackMetadata, TheHole>,
        >(Self::raw_outer_scope_info_or_feedback_metadata(this))
    }

    /// Get the outer scope info whether this function is compiled or not.
    #[inline]
    pub unsafe fn has_outer_scope_info(this: *const Self) -> bool {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut info)
        {
            return ScopeInfo::has_outer_scope_info(info.arrow());
        }
        if Self::is_compiled(this) {
            return false;
        }
        let maybe_outer_info = Self::outer_scope_info(this);
        if is_the_hole_tagged(maybe_outer_info.base) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn get_outer_scope_info(this: *const Self) -> Tagged<ScopeInfo> {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut info)
        {
            return ScopeInfo::outer_scope_info_2(info.arrow());
        }
        cast::<TaggedUnion<Union<ScopeInfo, TheHole>>, Tagged<ScopeInfo>, ScopeInfo, Union<ScopeInfo, TheHole>>(
            Self::outer_scope_info(this),
        )
    }

    #[inline]
    pub unsafe fn try_get_scope_info_for_merge(this: *const Self) -> Tagged<ScopeInfo> {
        let maybe_scope_info = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            return cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(maybe_scope_info);
        }
        let maybe_outer_scope_info_or_feedback = TaggedObject::from_tagged_impl(
            Self::raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(this, ACQUIRE_LOAD).base.base,
        );
        if is_scope_info(maybe_outer_scope_info_or_feedback) {
            return cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(maybe_outer_scope_info_or_feedback);
        }
        <Tagged<ScopeInfo>>::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    #[inline]
    pub unsafe fn try_get_outer_scope_info(this: *const Self) -> Tagged<ScopeInfo> {
        let mut scope_info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut scope_info)
        {
            if ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                return ScopeInfo::outer_scope_info_2(scope_info.arrow());
            }
            return <Tagged<ScopeInfo>>::from_tagged_read_only(get_read_only_roots().empty_scope_info());
        }
        synchronization_point!(string_view::of(c"BeforeGetOuterScopeInfo"));
        let mut outer_scope_info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<ScopeInfo, FeedbackMetadata, TheHole>,
            TaggedHeapObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(
            Self::raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(this, ACQUIRE_LOAD),
            &raw mut outer_scope_info,
        ) {
            return outer_scope_info;
        }
        <Tagged<ScopeInfo>>::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    pub unsafe fn set_outer_scope_info(
        this: *mut Self,
        value: TaggedUnion<Union<ScopeInfo, TheHole>>,
        mode: WriteBarrierMode,
    ) {
        Self::set_raw_outer_scope_info_or_feedback_metadata(
            this,
            <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged_union_2::<Union<ScopeInfo, TheHole>>(
                value,
            ),
            mode,
        );
    }

    /// [feedback metadata] Metadata template for feedback vectors of instances of
    /// this function.
    #[inline]
    pub unsafe fn has_feedback_metadata(this: *const Self) -> bool {
        let raw = Self::raw_outer_scope_info_or_feedback_metadata(this);
        is_feedback_metadata(raw.base)
    }

    #[inline]
    pub unsafe fn feedback_metadata(this: *const Self) -> Tagged<FeedbackMetadata> {
        cast::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
            Tagged<FeedbackMetadata>,
            FeedbackMetadata,
            Union3<ScopeInfo, FeedbackMetadata, TheHole>,
        >(Self::raw_outer_scope_info_or_feedback_metadata(this))
    }

    #[inline]
    pub unsafe fn feedback_metadata_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged<FeedbackMetadata> {
        let value = cast::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
            Tagged<FeedbackMetadata>,
            FeedbackMetadata,
            Union3<ScopeInfo, FeedbackMetadata, TheHole>,
        >(<TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::acquire_load::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        >(&raw const (*this).outer_scope_info_or_feedback_metadata));
        value
    }

    #[inline]
    pub unsafe fn set_feedback_metadata(
        this: *mut Self,
        value: Tagged<FeedbackMetadata>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::release_store::<
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        >(
            &raw mut (*this).outer_scope_info_or_feedback_metadata,
            this as *mut HeapObject,
            <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged::<FeedbackMetadata>(value),
            mode,
        );
    }

    /// Returns if this function has been compiled yet. Note: with bytecode
    /// flushing, any GC after this call is made could cause the function
    /// to become uncompiled. If you need to ensure the function remains compiled
    /// for some period of time, use IsCompiledScope instead.
    #[inline]
    pub unsafe fn is_compiled(this: *const Self) -> bool {
        Self::get_untrusted_data(this).base.ne(Smi::from_enum_builtin(builtin::CompileLazy).base)
            && !Self::has_uncompiled_data(this, get_current_isolate_for_sandbox())
    }

    /// Returns an IsCompiledScope which reports whether the function is compiled,
    /// and if compiled, will avoid the function becoming uncompiled while it is
    /// held.
    #[inline]
    pub unsafe fn is_compiled_scope_isolate(this: *const Self, isolate: *mut Isolate) -> IsCompiledScope {
        IsCompiledScope::with_shared(<Tagged<Self>>::from_ptr(this), isolate)
    }

    #[inline]
    pub unsafe fn is_compiled_scope_local_isolate(this: *const Self, isolate: *mut LocalIsolate) -> IsCompiledScope {
        rt::local!(v = IsCompiledScope::construct(<Tagged<Self>>::from_ptr(this), isolate));
        *v
    }
}

rt::forward!(SharedFunctionInfo as compiler::IsCompiledScope<Isolate>: is_compiled_scope(this: *const Self, isolate: *mut Isolate) -> IsCompiledScope = Self::is_compiled_scope_isolate);
rt::forward!(SharedFunctionInfo as compiler::IsCompiledScope<LocalIsolate>: is_compiled_scope(this: *const Self, isolate: *mut LocalIsolate) -> IsCompiledScope = Self::is_compiled_scope_local_isolate);

impl IsCompiledScope {
    #[inline]
    pub unsafe fn with_shared(shared: Tagged<SharedFunctionInfo>, isolate: *mut Isolate) -> Self {
        let mut this = Self { retain_code: MaybeHandle::<HeapObject>::new(), is_compiled: false };
        let mut data_obj =
            SharedFunctionInfo::get_trusted_data(shared.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data_obj,
            &raw mut code,
        ) {
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::assign::<
                TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                Union<BytecodeArray, InterpreterData>,
            >(&raw mut data_obj, Code::bytecode_or_interpreter_data(code.arrow()));
        }
        // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
        // there is DebugInfo, then it will hold both the debug and original
        // BytecodeArray strongly, so it doesn't matter which of those we hold.
        let mut bytecode = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<BytecodeArray>,
            BytecodeArray,
            CastTraitsBytecodeArray,
            (),
        >(data_obj, &raw mut bytecode)
        {
            this.retain_code = MaybeHandle::<HeapObject>::from_handle::<BytecodeArray>(handle::<
                Tagged<BytecodeArray>,
                BytecodeArray,
            >(bytecode, isolate));
            this.is_compiled = true;
        } else {
            let mut interpreter_data = <Tagged<InterpreterData>>::new();
            if try_cast_tagged_union::<
                Union<Smi, TrustedObject>,
                TaggedObject,
                Tagged<InterpreterData>,
                InterpreterData,
                CastTraitsInterpreterData,
                (),
            >(data_obj, &raw mut interpreter_data)
            {
                this.retain_code = MaybeHandle::<HeapObject>::from_handle::<BytecodeArray>(handle::<
                    Tagged<BytecodeArray>,
                    BytecodeArray,
                >(
                    InterpreterData::bytecode_array(interpreter_data.arrow()),
                    isolate,
                ));
                this.is_compiled = true;
            } else if is_uncompiled_data(data_obj.base) {
                this.retain_code = MaybeHandle::<HeapObject>::new();
                this.is_compiled = false;
            } else {
                this.retain_code = MaybeHandle::<HeapObject>::new();
                this.is_compiled = SharedFunctionInfo::is_compiled(shared.arrow());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, shared: Tagged<SharedFunctionInfo>, isolate: *mut LocalIsolate) {
        (*this).retain_code = MaybeHandle::<HeapObject>::new();
        (*this).is_compiled = false;
        let mut data_obj =
            SharedFunctionInfo::get_trusted_data(shared.arrow(), IsolateForSandbox::new::<LocalIsolate>(isolate));
        let default = move || {
            (*this).retain_code = MaybeHandle::<HeapObject>::new();
            (*this).is_compiled = SharedFunctionInfo::is_compiled(shared.arrow());
        };
        let mut data = <Tagged<TrustedObject>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<TrustedObject>,
            TrustedObject,
            CastTraitsTrustedObject,
            (),
        >(data_obj, &raw mut data)
        {
            let mut code = <Tagged<Code>>::new();
            if try_cast_tagged::<TrustedObject, TaggedHeapObject, Tagged<Code>, Code, CastTraitsCode, ()>(
                data,
                &raw mut code,
            ) {
                TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::assign::<
                    TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                    Union<BytecodeArray, InterpreterData>,
                >(&raw mut data_obj, Code::bytecode_or_interpreter_data(code.arrow()));
            }
            // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
            // there is DebugInfo, then it will hold both the debug and original
            // BytecodeArray strongly, so it doesn't matter which of those we hold.
            let mut bytecode = <Tagged<BytecodeArray>>::new();
            if try_cast_tagged::<
                TrustedObject,
                TaggedHeapObject,
                Tagged<BytecodeArray>,
                BytecodeArray,
                CastTraitsBytecodeArray,
                (),
            >(data, &raw mut bytecode)
            {
                (*this).retain_code =
                    MaybeHandle::<HeapObject>::from_handle::<BytecodeArray>(LocalHeap::new_persistent_handle::<
                        Tagged<BytecodeArray>,
                        BytecodeArray,
                    >(
                        LocalIsolate::heap_mut(isolate),
                        bytecode,
                    ));
                (*this).is_compiled = true;
            } else {
                let mut interpreter_data = <Tagged<InterpreterData>>::new();
                if try_cast_tagged::<
                    TrustedObject,
                    TaggedHeapObject,
                    Tagged<InterpreterData>,
                    InterpreterData,
                    CastTraitsInterpreterData,
                    (),
                >(data, &raw mut interpreter_data)
                {
                    (*this).retain_code =
                        MaybeHandle::<HeapObject>::from_handle::<BytecodeArray>(LocalHeap::new_persistent_handle::<
                            Tagged<BytecodeArray>,
                            BytecodeArray,
                        >(
                            LocalIsolate::heap_mut(isolate),
                            InterpreterData::bytecode_array(interpreter_data.arrow()),
                        ));
                    (*this).is_compiled = true;
                } else if is_2::<TrustedObject, TaggedHeapObject, UncompiledData, CastTraitsUncompiledData, ()>(data) {
                    (*this).retain_code = MaybeHandle::<HeapObject>::new();
                    (*this).is_compiled = false;
                } else {
                    default();
                }
            }
        } else {
            default();
        }
    }
}

impl IsBaselineCompiledScope {
    #[inline]
    pub unsafe fn new(shared: Tagged<SharedFunctionInfo>, isolate: *mut Isolate) -> Self {
        let mut this = Self { retain_code: MaybeHandle::<Code>::new(), is_compiled: false };
        let data_obj = SharedFunctionInfo::get_trusted_data(shared.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data_obj,
            &raw mut code,
        ) {
            this.retain_code = MaybeHandle::<Code>::from_handle::<Code>(handle::<Tagged<Code>, Code>(code, isolate));
            this.is_compiled = true;
        }
        this
    }
}

impl SharedFunctionInfo {
    /// Returns `false` if formal parameters include rest parameters, optional
    /// parameters, or destructuring parameters.
    /// TODO(caitp): make this a flag set during parsing
    #[inline]
    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        ScopeInfo::has_simple_parameters(Self::scope_info_with_tag(this, ACQUIRE_LOAD).arrow())
    }

    #[inline]
    pub unsafe fn can_collect_source_position(this: *mut Self, isolate: *mut Isolate) -> bool {
        // This function is called during heap iteration and so might see
        // dead-but-inconsistent SFIs, e.g. those referencing an unpublished trusted
        // object, so we need to check for that here.
        V8_FLAGS.enable_lazy_source_positions.to_bool()
            && !Self::has_unpublished_trusted_data(this, IsolateForSandbox::new::<Isolate>(isolate))
            && Self::has_bytecode_array(this)
            && !BytecodeArray::has_source_position_table(Self::get_bytecode_array_isolate(this, isolate).arrow())
    }

    #[inline]
    pub unsafe fn is_api_function(this: *const Self) -> bool {
        is_function_template_info(Self::get_untrusted_data(this))
    }

    #[inline]
    pub unsafe fn api_func_data(this: *const Self) -> Tagged<FunctionTemplateInfo> {
        cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(Self::get_untrusted_data(this))
    }

    #[inline]
    pub unsafe fn has_bytecode_array(this: *const Self) -> bool {
        let data = Self::get_trusted_data(this, get_current_isolate_for_sandbox());
        // If the SFI has no trusted data, get_trusted_data() will return Smi::zero().
        if HeapObject::is_smi::<Union<Smi, TrustedObject>>(data) {
            return false;
        }
        is_bytecode_array(data.base) || is_interpreter_data(data.base) || is_code(data.base)
    }

    #[inline]
    pub unsafe fn get_bytecode_array_isolate(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        let main_isolate = Isolate::get_main_thread_isolate_unsafe(isolate);
        Self::get_bytecode_array_internal(this, main_isolate)
    }

    #[inline]
    pub unsafe fn get_bytecode_array_local_isolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
    ) -> Tagged<BytecodeArray> {
        rt::object!(
            mutex_guard = MutexGuardIfOffThread::construct(LocalIsolate::shared_function_info_access(isolate), isolate)
        );
        let main_isolate = LocalIsolate::get_main_thread_isolate_unsafe(isolate);
        Self::get_bytecode_array_internal(this, main_isolate)
    }
}

rt::forward!(SharedFunctionInfo as GetBytecodeArray<Isolate>: get_bytecode_array(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> = Self::get_bytecode_array_isolate);
rt::forward!(SharedFunctionInfo as GetBytecodeArray<LocalIsolate>: get_bytecode_array(this: *const Self, isolate: *mut LocalIsolate) -> Tagged<BytecodeArray> = Self::get_bytecode_array_local_isolate);

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn get_bytecode_array_for_gc(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        // Can only be used during GC when all threads are halted.
        Self::get_bytecode_array_internal(this, isolate)
    }

    #[inline]
    pub unsafe fn get_bytecode_arrays(this: *const Self, isolate: *mut Isolate) -> BytecodeArrays {
        let mut debug_info = Self::try_get_debug_info(this, isolate);
        if debug_info.base.base.base.base.base.has_value()
            && DebugInfo::has_instrumented_bytecode_array(
                (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
            )
        {
            return {
                rt::local!(v, BytecodeArrays);
                *(*v).original() = DebugInfo::original_bytecode_array_isolate(
                    (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
                    isolate,
                );
                *(*v).active() = DebugInfo::debug_bytecode_array_with_isolate(
                    (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
                    isolate,
                );
                *v
            };
        }
        let active = Self::get_active_bytecode_array(this, isolate);
        {
            rt::local!(v, BytecodeArrays);
            *(*v).original() = active;
            *(*v).active() = active;
            *v
        }
    }

    #[inline]
    pub unsafe fn get_bytecode_array_internal(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        Self::get_bytecode_arrays(this, isolate).original().read_unaligned()
    }

    #[inline]
    pub unsafe fn get_active_bytecode_array(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        let mut data = Self::get_trusted_data(this, IsolateForSandbox::new::<Isolate>(isolate));
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data,
            &raw mut baseline_code,
        ) {
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::assign::<
                TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                Union<BytecodeArray, InterpreterData>,
            >(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.arrow()));
        }
        let mut bytecode_array = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<BytecodeArray>,
            BytecodeArray,
            CastTraitsBytecodeArray,
            (),
        >(data, &raw mut bytecode_array)
        {
            return bytecode_array;
        }
        InterpreterData::bytecode_array(
            sbx_cast_union::<Smi, TrustedObject, TaggedObject, InterpreterData, CastTraitsInterpreterData>(data)
                .arrow(),
        )
    }

    #[inline]
    pub unsafe fn set_active_bytecode_array(
        this: *mut Self,
        bytecode: Tagged<BytecodeArray>,
        isolate: IsolateForSandbox,
    ) {
        // We don't allow setting the active bytecode array on baseline-optimized
        // functions. They should have been flushed earlier.
        if Self::has_interpreter_data(this, isolate) {
            InterpreterData::set_bytecode_array(
                Self::interpreter_data(this, isolate).arrow(),
                bytecode,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::overwrite_bytecode_array(this, bytecode);
        }
    }

    /// Sets the bytecode for this SFI. This is only allowed when this SFI has not
    /// yet been compiled or if it has been "uncompiled", or in other words when
    /// there is no existing bytecode yet.
    #[inline]
    pub unsafe fn set_bytecode_array(this: *mut Self, bytecode: Tagged<BytecodeArray>) {
        Self::set_trusted_data(
            this,
            <Tagged<ExposedTrustedObject>>::from_tagged::<BytecodeArray>(bytecode),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Like set_bytecode_array but allows overwriting existing bytecode.
    #[inline]
    pub unsafe fn overwrite_bytecode_array(this: *mut Self, bytecode: Tagged<BytecodeArray>) {
        Self::set_trusted_data(
            this,
            <Tagged<ExposedTrustedObject>>::from_tagged::<BytecodeArray>(bytecode),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn interpreter_trampoline(this: *const Self, isolate: IsolateForSandbox) -> Tagged<Code> {
        InterpreterData::interpreter_trampoline(Self::interpreter_data(this, isolate).arrow())
    }

    #[inline]
    pub unsafe fn has_interpreter_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let mut data = Self::get_trusted_data(this, isolate);
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data,
            &raw mut baseline_code,
        ) {
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::assign::<
                TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                Union<BytecodeArray, InterpreterData>,
            >(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.arrow()));
        }
        is_interpreter_data(data.base)
    }

    #[inline]
    pub unsafe fn interpreter_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<InterpreterData> {
        let mut data = Self::get_trusted_data(this, isolate);
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data,
            &raw mut baseline_code,
        ) {
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::assign::<
                TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                Union<BytecodeArray, InterpreterData>,
            >(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.arrow()));
        }
        sbx_cast_union::<Smi, TrustedObject, TaggedObject, InterpreterData, CastTraitsInterpreterData>(data)
    }

    #[inline]
    pub unsafe fn set_interpreter_data(
        this: *mut Self,
        isolate: *mut Isolate,
        interpreter_data: Tagged<InterpreterData>,
        mode: WriteBarrierMode,
    ) {
        Self::set_trusted_data(
            this,
            <Tagged<ExposedTrustedObject>>::from_tagged::<InterpreterData>(interpreter_data),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_baseline_code(this: *const Self) -> bool {
        let data = Self::get_trusted_data(this, get_current_isolate_for_sandbox());
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            data,
            &raw mut code,
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn baseline_code(this: *const Self, tag: AcquireLoadTag) -> Tagged<Code> {
        let isolate = get_current_isolate_for_sandbox();
        let code = Self::get_trusted_data_as::<Code>(this, isolate);
        let _cmp = cmp_eq_impl_code_kind(Code::kind(code.arrow()), CodeKind::BASELINE);
        rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::BASELINE");
        code
    }

    #[inline]
    pub unsafe fn set_baseline_code(
        this: *mut Self,
        baseline_code: Tagged<Code>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        Self::set_trusted_data(this, <Tagged<ExposedTrustedObject>>::from_tagged::<Code>(baseline_code), mode);
    }

    #[inline]
    pub unsafe fn flush_baseline_code(this: *mut Self) {
        let new_data = <Tagged<TrustedObject>>::from_tagged_union::<Union<BytecodeArray, InterpreterData>>(
            Code::bytecode_or_interpreter_data(Self::baseline_code(this, ACQUIRE_LOAD).arrow()),
        );
        Self::set_trusted_data(
            this,
            trusted_cast::<Tagged<TrustedObject>, Tagged<ExposedTrustedObject>, ExposedTrustedObject, TrustedObject>(
                new_data,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_wasm_function_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_wasm_function_data(Self::get_trusted_data(this, isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_exported_function_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_wasm_exported_function_data(Self::get_trusted_data(this, isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_capi_function_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_wasm_capi_function_data(Self::get_trusted_data(this, isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_resume_data(this: *const Self) -> bool {
        is_wasm_resume_data(Self::get_untrusted_data(this))
    }

    /// Note: The accessors below will read a trusted pointer; when accessing it
    /// again, you must assume that it might have been swapped out e.g. by a
    /// concurrently running worker.
    #[inline]
    pub unsafe fn wasm_function_data(this: *const Self) -> Tagged<WasmFunctionData> {
        // TODO(saelo): It would be nicer if the caller provided an
        // IsolateForSandbox.
        let isolate = get_current_isolate_for_sandbox();
        Self::get_trusted_data_as::<WasmFunctionData>(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data(this: *const Self) -> Tagged<WasmExportedFunctionData> {
        let isolate = get_current_isolate_for_sandbox();
        Self::get_trusted_data_as::<WasmExportedFunctionData>(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data(this: *const Self) -> Tagged<WasmCapiFunctionData> {
        let isolate = get_current_isolate_for_sandbox();
        Self::get_trusted_data_as::<WasmCapiFunctionData>(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_resume_data(this: *const Self) -> Tagged<WasmResumeData> {
        cast::<TaggedObject, Tagged<WasmResumeData>, WasmResumeData, Object>(Self::get_untrusted_data(this))
    }

    /// builtin corresponds to the auto-generated Builtin enum.
    #[inline]
    pub unsafe fn has_builtin_id(this: *const Self) -> bool {
        let data = Self::get_untrusted_data(this);
        HeapObject::is_smi_object(data) && Builtins::IsBuiltinId_2(Smi::to_int(data))
    }

    #[inline]
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        let id = Smi::to_int(Self::get_untrusted_data(this));
        // The builtin id is read from the heap and so must be assumed to be
        // untrusted in the sandbox attacker model. As it is considered trusted by
        // e.g. `get_code` (when fetching the code for this SFI), we validate it here.
        sbxcheck!(Builtins::IsBuiltinId_2(id), c"Builtins::IsBuiltinId(id)");
        Builtins::FromInt(id)
    }

    #[inline]
    pub unsafe fn set_builtin_id(this: *mut Self, builtin: Builtin) {
        Self::set_untrusted_data(
            this,
            TaggedObject::from_tagged_impl(Smi::from_int(builtin).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_uncompiled_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data(Self::get_trusted_data(this, isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<UncompiledData> {
        Self::get_trusted_data_as::<UncompiledData>(this, isolate)
    }

    #[inline]
    pub unsafe fn set_uncompiled_data(
        this: *mut Self,
        uncompiled_data: Tagged<UncompiledData>,
        mode: WriteBarrierMode,
    ) {
        Self::set_trusted_data(
            this,
            <Tagged<ExposedTrustedObject>>::from_tagged::<UncompiledData>(uncompiled_data),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_uncompiled_data_with_preparse_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data_with_preparse_data(Self::get_trusted_data(this, isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged<UncompiledDataWithPreparseData> {
        let data = Self::uncompiled_data(this, isolate);
        // TODO(saelo): this SBXCHECK is needed because our type tags don't currently
        // support type hierarchies.
        sbx_cast::<UncompiledData, UncompiledDataWithPreparseData, CastTraitsUncompiledDataWithPreparseData>(data)
    }

    #[inline]
    pub unsafe fn has_uncompiled_data_without_preparse_data(this: *const Self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data_without_preparse_data(Self::get_trusted_data(this, isolate).base)
    }

    /// Clear out pre-parsed scope data from UncompiledDataWithPreparseData,
    /// turning it into UncompiledDataWithoutPreparseData.
    #[inline]
    pub unsafe fn clear_preparse_data(this: *mut Self, isolate: IsolateForSandbox) {
        let data = Self::uncompiled_data_with_preparse_data(this, isolate);
        // Trim off the pre-parsed scope data from the uncompiled data by swapping the
        // map, leaving only an uncompiled data without pre-parsed scope.
        let no_gc = DisallowGarbageCollection::new();
        let heap = Isolate::heap_mut(Isolate::Current());
        // We are basically trimming that object to its supertype, so recorded slots
        // within the object don't need to be invalidated.
        Heap::notify_object_layout_change(
            heap,
            data.base,
            &raw const no_gc,
            InvalidateRecordedSlots::new(false),
            InvalidateExternalPointerSlots::new(false),
            0,
        );
        const { assert!(size_of::<UncompiledDataWithoutPreparseData>() < size_of::<UncompiledDataWithPreparseData>()) };
        const { assert!(size_of::<UncompiledDataWithoutPreparseData>() == size_of::<UncompiledData>()) };
        // Fill the remaining space with filler and clear slots in the trimmed area.
        let old_size = HeapObject::size(data.arrow() as *const HeapObject);
        Heap::notify_object_size_change(
            heap,
            data.base,
            old_size,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            ClearRecordedSlots::new(true),
        );
        // Swap the map.
        HeapObject::set_map_isolate::<Isolate>(
            data.arrow() as *mut HeapObject,
            Heap::isolate(heap),
            <Tagged<Map>>::from_tagged_read_only(get_read_only_roots().uncompiled_data_without_preparse_data_map()),
            RELEASE_STORE,
        );
        // Ensure that the clear was successful.
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn init_after_bytecode_flush(
        this: *mut Self,
        isolate: *mut Isolate,
        inferred_name: Tagged<String>,
        start_position: i32,
        end_position: i32,
        gc_notify_updated_slot: *mut function_7<
            *mut TaggedHeapObject,
            *mut CompressedObjectSlot,
            *mut TaggedHeapObject,
        >,
    ) {
        Self::set_inferred_name(this, inferred_name, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::call_2(
            gc_notify_updated_slot,
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*this).inferred_name as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            inferred_name.base,
        );
        Self::set_start_position(this, start_position);
        Self::set_end_position(this, end_position);
        ExposedTrustedObject::init_and_publish(this as *mut ExposedTrustedObject, isolate);
    }
}

impl SharedFunctionInfo {
    /// The inferred_name is inferred from variable or property assignment of this
    /// function. It is used to facilitate debugging and profiling of JavaScript
    /// code written in OO style, where almost all functions are anonymous but are
    /// assigned to object properties.
    #[inline]
    pub unsafe fn has_inferred_name(this: *mut Self) -> bool {
        let scope_info = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(scope_info) {
            return ScopeInfo::has_inferred_function_name(
                cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(scope_info).arrow(),
            );
        }
        Self::has_uncompiled_data(this, get_current_isolate_for_sandbox())
    }

    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> Tagged<String> {
        let maybe_scope_info = Self::name_or_scope_info(this, ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            let scope_info = cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(maybe_scope_info);
            if ScopeInfo::has_inferred_function_name(scope_info.arrow()) {
                let name = ScopeInfo::inferred_function_name_2(scope_info.arrow());
                if is_string(name) {
                    return cast::<TaggedObject, Tagged<String>, String, Object>(name);
                }
            }
        } else {
            let isolate = get_current_isolate_for_sandbox();
            if Self::has_uncompiled_data(this, isolate) {
                return UncompiledData::inferred_name(Self::uncompiled_data(this, isolate).arrow());
            }
        }
        <Tagged<String>>::from_tagged_internalized_string(get_read_only_roots().empty_string())
    }

    /// Whether this function is defined in user-provided JavaScript code.
    #[inline]
    pub unsafe fn is_user_java_script(this: *const Self) -> bool {
        let script_obj = TaggedObject::from_tagged_impl(Self::script(this).base);
        if is_undefined_object(script_obj) {
            return false;
        }
        let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(script_obj);
        Script::is_user_java_script(script.arrow())
    }

    /// Tells whether this function should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    #[inline]
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        if Self::has_wasm_exported_function_data(this, get_current_isolate_for_sandbox()) {
            return false;
        }
        Self::is_user_java_script(this)
    }

    #[inline]
    pub unsafe fn can_discard_compiled(this: *const Self, out_data: *mut TaggedUnionInterpreterData) -> bool {
        let data = Self::get_trusted_data(this, get_current_isolate_for_sandbox());
        // If the SFI has no trusted data, get_trusted_data() will return Smi::zero().
        if HeapObject::is_smi::<Union<Smi, TrustedObject>>(data) {
            return false;
        }
        let mut discardable_data = TaggedUnionInterpreterData::new();
        if !try_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            TaggedUnionInterpreterData,
            Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>,
            Union<Smi, TrustedObject>,
            (),
            (),
            (),
            (),
            (),
            (),
            false,
        >(data, &raw mut discardable_data)
        {
            return false;
        }
        if !out_data.is_null() {
            *out_data = discardable_data;
        }
        true
    }

    #[inline]
    pub unsafe fn is_class_constructor(this: *const Self) -> bool {
        Self::flags(this, RELAXED_LOAD).is_class_constructor()
    }

    /// Whether or not the number of expected properties may change.
    #[inline]
    pub unsafe fn set_are_properties_final(this: *mut Self, value: bool) {
        if Self::is_class_constructor(this) {
            Self::set_properties_are_final(this, value);
        }
    }

    /// Whether or not the number of expected properties may change.
    #[inline]
    pub unsafe fn are_properties_final(this: *const Self) -> bool {
        let bit = Self::properties_are_final(this);
        bit && Self::is_class_constructor(this)
    }
}

impl SharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Tagged<SharedFunctionInfo> { (*this).shared_info.load() }

    #[inline]
    pub unsafe fn set_shared_info(this: *mut Self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        <TaggedMember<SharedFunctionInfo>>::store(
            &raw mut (*this).shared_info,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn block_ids(this: *const Self) -> Tagged<ByteArray> { (*this).block_ids.load() }

    #[inline]
    pub unsafe fn set_block_ids(this: *mut Self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        <TaggedMember<ByteArray>>::store(&raw mut (*this).block_ids, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> Tagged<ByteArray> { (*this).counts.load() }

    #[inline]
    pub unsafe fn set_counts(this: *mut Self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        <TaggedMember<ByteArray>>::store(&raw mut (*this).counts, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn branches(this: *const Self) -> Tagged<ByteArray> { (*this).branches.load() }

    #[inline]
    pub unsafe fn set_branches(this: *mut Self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        <TaggedMember<ByteArray>>::store(&raw mut (*this).branches, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<String> { (*this).name.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).name, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> Tagged<String> { (*this).schedule.load() }

    #[inline]
    pub unsafe fn set_schedule(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).schedule, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> Tagged<String> { (*this).code.load() }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).code, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> TaggedSmi { (*this).hash.load_smi() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: TaggedSmi) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).hash,
            this as *mut HeapObject,
            value,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}

impl SharedFunctionInfo {
    pub unsafe fn get_trusted_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> TaggedUnion<Union<Smi, TrustedObject>, TaggedObject> {
        trusted_cast::<
            TaggedObject,
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Union<Smi, TrustedObject>,
            Object,
        >(TrustedPointerMember::<ExposedTrustedObject>::load_if_published(
            &raw const (*this).trusted_function_data,
            isolate,
        ))
    }

    pub unsafe fn hash(this: *mut Self) -> u32 {
        // Hash SharedFunctionInfo based on its start position and script id. Note: we
        // don't use the function's literal id since getting that is slow for compiled
        // functions.
        let start_pos = Self::start_position(this);
        let script_id: i32 = if is_script_heap_object(Self::script(this)) {
            Script::id(cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(this)).arrow())
        } else {
            0
        };
        hash_combine(start_pos, &raw const script_id) as u32
    }

    /// Initializes the SharedFunctionInfo after allocation. Leaves the
    /// SharedFunctionInfo in a state where it is safe for the GC to visit it.
    ///
    /// Important: These constructors MUST not allocate.
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, unique_id: i32) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data = TrustedPointerMember::<ExposedTrustedObject>::new();
        <TaggedMember<Object>>::construct_from_object(
            &raw mut (*this).untrusted_function_data,
            Smi::from_enum_builtin(builtin::Illegal),
        );
        <TaggedMember<Union3<Smi, String, ScopeInfo>>>::construct::<TaggedObject>(
            &raw mut (*this).name_or_scope_info,
            Self::NO_SHARED_NAME_SENTINEL,
        );
        <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::construct_from_read_only::<
            TheHole,
            TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        >(
            &raw mut (*this).outer_scope_info_or_feedback_metadata, AllocationWitness::roots(witness).the_hole_value()
        );
        <TaggedMember<HeapObject>>::construct_from_read_only_undefined(
            &raw mut (*this).script,
            AllocationWitness::roots(witness).undefined_value(),
        );
        (*this).length = 0;
        (*this).formal_parameter_count = js_parameter_count(0) as u16;
        (*this).function_token_offset = 0;
        (*this).expected_nof_properties = 0;
        (*this).flags2 = SharedFunctionInfoFlags2::new();
        (*this).flags =
            AtomicSharedFunctionInfoFlags::from_d(SharedFunctionInfoFlags::new().with_construct_as_builtin(true));
        (*this).function_literal_id = atomic::<i32, AtomicBaseTrue<i32>>::from_d(INVALID_INFO_ID);
        (*this).unique_id = unique_id;
        (*this).age = atomic::<u16, AtomicBaseTrue<u16>>::from_d(0);
        (*this).feedback_slot = atomic::<u16, AtomicBaseTrue<u16>>::from_d(0);
        Self::update_function_map_index(this);
    }

    pub unsafe fn construct_with_other(
        this: *mut Self,
        witness: *const AllocationWitness,
        other: Tagged<Self>,
        isolate: IsolateForSandbox,
    ) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data = TrustedPointerMember::<ExposedTrustedObject>::new();
        <TaggedMember<Object>>::construct_from_object(
            &raw mut (*this).untrusted_function_data,
            Smi::from_enum_builtin(builtin::Illegal),
        );
        <TaggedMember<Union3<Smi, String, ScopeInfo>>>::construct::<TaggedObject>(
            &raw mut (*this).name_or_scope_info,
            Self::NO_SHARED_NAME_SENTINEL,
        );
        (*this).outer_scope_info_or_feedback_metadata =
            <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::new();
        (*this).script = <TaggedMember<HeapObject>>::new();
        (*this).length = 0;
        (*this).formal_parameter_count = js_parameter_count(0) as u16;
        (*this).function_token_offset = 0;
        (*this).expected_nof_properties = 0;
        (*this).flags2 = SharedFunctionInfoFlags2::new();
        (*this).flags =
            AtomicSharedFunctionInfoFlags::from_d(SharedFunctionInfoFlags::new().with_construct_as_builtin(true));
        (*this).function_literal_id = atomic::<i32, AtomicBaseTrue<i32>>::from_d(INVALID_INFO_ID);
        (*this).age = atomic::<u16, AtomicBaseTrue<u16>>::from_d(0);
        (*this).feedback_slot = atomic::<u16, AtomicBaseTrue<u16>>::from_d(0);
        Self::copy_from(this, other, isolate);
    }

    /// LINT.IfChange(get_shared_function_info_code)
    pub unsafe fn get_code(this: *const Self, isolate: *mut Isolate) -> Tagged<Code> {
        if Self::has_trusted_data(this) {
            let trusted_data = Self::get_trusted_data(this, IsolateForSandbox::new::<Isolate>(isolate));
            if is_bytecode_array(trusted_data.base) {
                // Having a bytecode array means we are a compiled, interpreted function.
                return Builtins::code(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline);
            }
            let mut code = <Tagged<Code>>::new();
            if try_cast_tagged_union::<Union<Smi, TrustedObject>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
                trusted_data,
                &raw mut code,
            ) {
                // Having baseline Code means we are a compiled, baseline function.
                let _cmp = cmp_eq_impl_code_kind(Code::kind(code.arrow()), CodeKind::BASELINE);
                rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::BASELINE");
                return code;
            }
            if is_interpreter_data(trusted_data.base) {
                let mut code = Self::interpreter_trampoline(this, IsolateForSandbox::new::<Isolate>(isolate));
                return code;
            }
            if is_uncompiled_data(trusted_data.base) {
                // Having uncompiled data (with or without scope) means we need to
                // compile.
                return Builtins::code(Isolate::builtins(isolate), builtin::CompileLazy);
            }
            // Wasm functions (WasmExportedFunction and WasmCapiFunction) install their
            // wrapper code directly into the JSDispatchTable at creation time (and on
            // tier-up), rather than storing it on the SharedFunctionInfo.
            check!(!is_wasm_function_data(trusted_data.base), c"!IsWasmFunctionData(trusted_data)");
        } else {
            let untrusted_data = Self::get_untrusted_data(this);
            if HeapObject::is_smi_object(untrusted_data) {
                // Holding a Smi means we are a builtin.
                return Builtins::code(Isolate::builtins(isolate), Self::builtin_id(this));
            }
            if is_function_template_info(untrusted_data) {
                // Having a function template info means we are an API function.
                return Builtins::code(Isolate::builtins(isolate), builtin::HandleApiCallOrConstruct);
            }
            if is_wasm_resume_data(untrusted_data) {
                if matches!(
                    OnResume::from_raw(WasmResumeData::on_resume(
                        cast::<TaggedObject, Tagged<WasmResumeData>, WasmResumeData, Object>(untrusted_data).arrow()
                    )),
                    OnResume::Continue
                ) {
                    return Builtins::code(Isolate::builtins(isolate), builtin::WasmResume);
                } else {
                    return Builtins::code(Isolate::builtins(isolate), builtin::WasmReject);
                }
            }
        }
        unreachable!()
    }
}

impl SharedFunctionInfoScriptIterator {
    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:get_shared_function_info_code)

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, script: Tagged<Script>) {
        Self::construct(this, handle::<Tagged<WeakFixedArray>, WeakFixedArray>(Script::infos(script.arrow()), isolate));
    }

    pub unsafe fn construct(this: *mut Self, infos: Handle<WeakFixedArray>) {
        (*this).infos = infos;
        (*this).index = 0;
    }

    pub unsafe fn next(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        let infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            (*this).infos.arrow().arrow() as *const FixedArrayBase
        ));
        while (*this).index < infos_len {
            let raw = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                (*this).infos.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                {
                    let v = (*this).index;
                    (*this).index = v.wrapping_add(1);
                    v
                },
            );
            let mut heap_object = TaggedHeapObject::new();
            if !raw.base.get_heap_object_with_result_weak(&raw mut heap_object)
                || !is_shared_function_info_heap_object(heap_object)
            {
                continue;
            }
            return cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heap_object);
        }
        <Tagged<SharedFunctionInfo>>::new()
    }

    /// Reset the iterator to run on |script|.
    pub unsafe fn reset(this: *mut Self, isolate: *mut Isolate, script: Tagged<Script>) {
        (*this).infos = handle::<Tagged<WeakFixedArray>, WeakFixedArray>(Script::infos(script.arrow()), isolate);
        (*this).index = 0;
    }
}

impl SharedFunctionInfo {
    pub unsafe fn set_script_isolate_for_sandbox(
        this: *mut Self,
        isolate: IsolateForSandbox,
        roots: ReadOnlyRoots,
        script_object: TaggedHeapObject,
        function_literal_id: i32,
        reset_preparsed_scope_data: bool,
    ) {
        if Self::script(this).base.eq(script_object.base) {
            return;
        }
        if reset_preparsed_scope_data && Self::has_uncompiled_data_with_preparse_data(this, isolate) {
            Self::clear_preparse_data(this, isolate);
        }
        // Add shared function info to new script's list. If a collection occurs,
        // the shared function info may be temporarily in two lists.
        // This is okay because the gc-time processing of these lists can tolerate
        // duplicates.
        if is_script_heap_object(script_object) {
            let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(script_object);
            let list = Script::infos(script.arrow());
            // Release-store: this SFI was just allocated and initialised; the infos()
            // array is read concurrently by
            // BackgroundMergeTask::begin_merge_in_background.
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value_release_store_tag::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(list.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, function_literal_id as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Self>(make_weak::<Self>(<Tagged<Self>>::from_ptr(this))), RELEASE_STORE, DEFAULT_MODE);
        } else {
            // Remove shared function info from old script's list.
            let old_script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(this));
            let list = Script::infos(old_script.arrow());
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(list.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, function_literal_id as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_read_only::<Undefined>(roots.undefined_value()), DEFAULT_MODE);
        }
        // Finally set new script.
        Self::set_script(this, script_object, RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Copy the data from another SharedFunctionInfo. Used for copying data into
    /// and out of a placeholder SharedFunctionInfo, for off-thread compilation
    /// which is not allowed to touch a main-thread-visible SharedFunctionInfo.
    pub unsafe fn copy_from(this: *mut Self, other: Tagged<Self>, isolate: IsolateForSandbox) {
        Self::set_name_or_scope_info(
            this,
            Self::name_or_scope_info(other.arrow(), ACQUIRE_LOAD),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_outer_scope_info_or_feedback_metadata(
            this,
            Self::outer_scope_info_or_feedback_metadata(other.arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_script(
            this,
            Self::script_with_acquire_load_tag(other.arrow(), ACQUIRE_LOAD),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_length(this, Self::length(other.arrow()));
        Self::set_formal_parameter_count(this, Self::formal_parameter_count(other.arrow()));
        Self::set_function_token_offset(this, Self::function_token_offset(other.arrow()));
        Self::set_expected_nof_properties(this, Self::expected_nof_properties(other.arrow()));
        Self::set_flags2(this, Self::flags2(other.arrow()));
        Self::set_flags(this, Self::flags(other.arrow(), RELAXED_LOAD), RELAXED_STORE);
        Self::set_function_literal_id(this, Self::function_literal_id(other.arrow(), RELAXED_LOAD), RELAXED_STORE);
        Self::set_unique_id(this, Self::unique_id(other.arrow()));
        Self::set_age(this, 0);
        // Install code last to ensure that the entire SFI is properly initialized if
        // it's compiled.
        if Self::has_trusted_data(other.arrow()) {
            Self::set_trusted_data(
                this,
                trusted_cast::<
                    TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
                    Tagged<ExposedTrustedObject>,
                    ExposedTrustedObject,
                    Union<Smi, TrustedObject>,
                >(Self::get_trusted_data(other.arrow(), isolate)),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_untrusted_data(
                this,
                Self::get_untrusted_data(other.arrow()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_feedback_slot(this, Self::feedback_slot(other.arrow()));
    }

    /// All DebugInfo accessors forward to the Debug object which stores DebugInfo
    /// objects in a sidetable.
    pub unsafe fn has_debug_info(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::has_debug_info(Isolate::debug(isolate), <Tagged<Self>>::from_ptr(this))
    }

    /// Needs to be kept in sync with Scope::unique_id_in_script and
    /// ScopeInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::function_literal_id(this, RELAXED_LOAD) == FUNCTION_LITERAL_ID_TOP_LEVEL {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if matches!(Self::syntax_kind(this), FunctionSyntaxKind::Wrapped) {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        Self::start_position(this).wrapping_add(is_default_constructor(Self::kind(this)) as i32)
    }

    pub unsafe fn get_debug_info(this: *const Self, isolate: *mut Isolate) -> Tagged<DebugInfo> {
        *optional::<Tagged<DebugInfo>>::value_move(&mut Debug::try_get_debug_info(
            Isolate::debug(isolate),
            <Tagged<Self>>::from_ptr(this),
        ))
    }

    pub unsafe fn try_get_debug_info(this: *const Self, isolate: *mut Isolate) -> optional<Tagged<DebugInfo>> {
        Debug::try_get_debug_info(Isolate::debug(isolate), <Tagged<Self>>::from_ptr(this))
    }

    pub unsafe fn has_break_info(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::has_break_info(Isolate::debug(isolate), <Tagged<Self>>::from_ptr(this))
    }

    pub unsafe fn break_at_entry(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::break_at_entry(Isolate::debug(isolate), <Tagged<Self>>::from_ptr(this))
    }

    pub unsafe fn has_coverage_info(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::has_coverage_info(Isolate::debug(isolate), <Tagged<Self>>::from_ptr(this))
    }

    pub unsafe fn get_coverage_info(this: *const Self, isolate: *mut Isolate) -> Tagged<CoverageInfo> {
        cast::<
            TaggedUnion<Union<CoverageInfo, Undefined>>,
            Tagged<CoverageInfo>,
            CoverageInfo,
            Union<CoverageInfo, Undefined>,
        >(DebugInfo::coverage_info(Self::get_debug_info(this, isolate).arrow()))
    }

    /// The function's name if it is non-empty, otherwise the inferred name.
    pub unsafe fn debug_name_c_str(this: *const Self) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        if Self::has_wasm_exported_function_data(this, get_current_isolate_for_sandbox()) {
            return WasmExportedFunction::get_debug_name(WasmInternalFunction::sig(
                WasmFunctionData::internal(Self::wasm_exported_function_data(this).arrow() as *const WasmFunctionData)
                    .arrow(),
            ));
        }
        let mut function_name = Self::name(this);
        if String::length(function_name.arrow()) == 0 {
            function_name = Self::inferred_name(this);
        }
        String::to_c_string(function_name.arrow(), std::ptr::null_mut::<usize>())
    }

    pub unsafe fn debug_name(
        isolate: *mut Isolate,
        shared: DirectHandle<Self>,
        allow_allocation: AllowAllocation,
    ) -> Handle<String> {
        if Self::has_wasm_exported_function_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) && *AllowAllocation::to_bool(&raw const allow_allocation)
        {
            return Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                string_view::from_s(rt::scoped(Self::debug_name_c_str(shared.arrow().arrow().arrow())).0.get()),
                AllocationType::Young,
            )
            .to_handle_checked();
        }
        let function_kind = Self::kind(shared.arrow().arrow().arrow());
        if is_class_initializer_function(function_kind) {
            return Handle::from_handle::<InternalizedString>(
                if is_class_instance_initializer_function(function_kind) {
                    FactoryBase::<Factory>::instance_members_initializer_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                } else {
                    FactoryBase::<Factory>::static_initializer_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                },
            );
        }
        let mut function_name = Self::name(shared.arrow().arrow().arrow());
        if String::length(function_name.arrow()) == 0 {
            function_name = Self::inferred_name(shared.arrow().arrow().arrow());
        }
        handle::<Tagged<String>, String>(function_name, isolate)
    }

    /// Used for flags such as --turbo-filter.
    pub unsafe fn passes_filter(this: *mut Self, raw_filter: *const i8) -> bool {
        // Filters are almost always "*", so check for that and exit quickly.
        if *raw_filter.add(0) as u8 == b'*' && *raw_filter.add(1) == 0 {
            return true;
        }
        passes_filter(
            string_view::from_s(rt::scoped(Self::debug_name_c_str(this)).0.get()),
            string_view::from_s(raw_filter),
        )
    }

    /// [source code]: Source code for the function.
    pub unsafe fn has_source_code(this: *const Self) -> bool {
        !is_undefined(Self::script(this))
            && !is_undefined(
                Script::source(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(this)).arrow(),
                )
                .base,
            )
            && String::length(
                cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                    Script::source(
                        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(this)).arrow(),
                    ),
                )
                .arrow(),
            ) > 0
    }

    /// Discard the compiled metadata. If called during GC then
    /// |gc_notify_updated_slot| should be used to record any slot updates.
    pub unsafe fn discard_compiled_metadata(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: *mut function_7<
            *mut TaggedHeapObject,
            *mut CompressedObjectSlot,
            *mut TaggedHeapObject,
        >,
    ) {
        if Self::has_feedback_metadata(this) {
            if V8_FLAGS.trace_flush_code.to_bool() {
                rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
                print_f_io_file(
                    CodeTracerScope::file(&raw const scope),
                    c"[discarding compiled metadata for ".as_ptr(),
                    rt::va!(),
                );
                short_print(
                    TaggedObject::from_heap_object(this as *const HeapObject),
                    CodeTracerScope::file(&raw const scope),
                );
                print_f_io_file(CodeTracerScope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
            }
            if ScopeInfo::has_outer_scope_info(Self::scope_info(this).arrow()) {
                let outer_scope_info = ScopeInfo::outer_scope_info_2(Self::scope_info(this).arrow());
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                Self::set_raw_outer_scope_info_or_feedback_metadata(
                    this,
                    <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged::<ScopeInfo>(
                        outer_scope_info,
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::call_2(
                    gc_notify_updated_slot,
                    TaggedHeapObject::from_heap_object(this as *const HeapObject),
                    HeapObject::raw_field(
                        this as *const HeapObject,
                        offset_of!(Self, outer_scope_info_or_feedback_metadata) as i32,
                    ),
                    outer_scope_info.base,
                );
            } else {
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                Self::set_raw_outer_scope_info_or_feedback_metadata(
                    this,
                    <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged_read_only::<TheHole>(
                        ReadOnlyRoots::from_isolate(isolate).the_hole_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // TODO(rmcilroy): Possibly discard ScopeInfo here as well.
    }

    pub unsafe fn discard_compiled(isolate: *mut Isolate, shared_info: DirectHandle<Self>) {
        let inferred_name_val =
            Handle::<String>::with_object(Self::inferred_name(shared_info.arrow().arrow().arrow()), isolate);
        let start_position = Self::start_position(shared_info.arrow().arrow().arrow());
        let end_position = Self::end_position(shared_info.arrow().arrow().arrow());
        let mut data = MaybeDirectHandle::<UncompiledData>::new();
        if !Self::has_uncompiled_data_with_preparse_data(
            shared_info.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) {
            // Create a new UncompiledData, without pre-parsed scope.
            data = MaybeDirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data(
                FactoryBase::<Factory>::new_uncompiled_data_without_preparse_data::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    DirectHandle::<String>::from_handle(inferred_name_val),
                    start_position,
                    end_position,
                ),
            );
        }
        // If the GC runs after changing one but not both fields below, it could see
        // the SharedFunctionInfo in an unexpected state.
        {
            rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
            Self::discard_compiled_metadata(shared_info.arrow().arrow().arrow(), isolate, {
                function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct::<
                    SharedFunctionInfoClosure,
                >(t.p(), SharedFunctionInfoClosure { _empty: 0 });
                t.live()
            });
        }
        // Replace compiled data with a new UncompiledData object.
        if Self::has_uncompiled_data_with_preparse_data(
            shared_info.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) {
            // If this is uncompiled data with a pre-parsed scope data, we can just
            // clear out the scope data and keep the uncompiled data.
            Self::clear_preparse_data(shared_info.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate));
        } else {
            // Update the function data to point to the UncompiledData without preparse
            // data created above. Use the raw function data setter to avoid validity
            // checks, since we're performing the unusual task of decompiling.
            Self::set_trusted_data(
                shared_info.arrow().arrow().arrow(),
                <Tagged<ExposedTrustedObject>>::from_tagged::<UncompiledData>(data.to_handle_checked().deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn get_source_code(isolate: *mut Isolate, shared: DirectHandle<Self>) -> DirectHandle<Object> {
        if !Self::has_source_code(shared.arrow().arrow().arrow()) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let source = Handle::<String>::with_object(
            cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                Script::source(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(
                        shared.arrow().arrow().arrow(),
                    ))
                    .arrow(),
                ),
            ),
            isolate,
        );
        DirectHandle::from_handle_string(Factory::new_sub_string_handle(
            Isolate::factory(isolate),
            source,
            Self::start_position(shared.arrow().arrow().arrow()) as u32,
            Self::end_position(shared.arrow().arrow().arrow()) as u32,
        ))
    }

    pub unsafe fn get_source_code_harmony(isolate: *mut Isolate, shared: DirectHandle<Self>) -> Handle<Object> {
        if !Self::has_source_code(shared.arrow().arrow().arrow()) {
            return Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let script_source = Handle::<String>::with_object(
            cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                Script::source(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(
                        shared.arrow().arrow().arrow(),
                    ))
                    .arrow(),
                ),
            ),
            isolate,
        );
        let start_pos = Self::function_token_position(shared.arrow().arrow().arrow());
        let source = Factory::new_sub_string_handle(
            Isolate::factory(isolate),
            script_source,
            start_pos as u32,
            Self::end_position(shared.arrow().arrow().arrow()) as u32,
        );
        if !Self::is_wrapped(shared.arrow().arrow().arrow()) {
            return Handle::from_handle::<String>(source);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_c_string_literal::<10, 10>(builder, rt::literal(b"function \0"));
        IncrementalStringBuilder::append_string_string(
            builder,
            DirectHandle::<String>::with_object(Self::name(shared.arrow().arrow().arrow()), isolate),
        );
        IncrementalStringBuilder::append_character(builder, b'(');
        let args = DirectHandle::<FixedArray>::with_object(
            Script::wrapped_arguments(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(Self::script(
                    shared.arrow().arrow().arrow(),
                ))
                .arrow(),
            ),
            isolate,
        );
        let argc = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            args.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        for i in 0..argc {
            if i > 0 {
                IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b", \0"));
            }
            IncrementalStringBuilder::append_string_string(
                builder,
                DirectHandle::<String>::with_object(
                    cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                        args.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )),
                    isolate,
                ),
            );
        }
        IncrementalStringBuilder::append_c_string_literal::<5, 5>(builder, rt::literal(b") {\n\0"));
        IncrementalStringBuilder::append_string_string(builder, DirectHandle::<String>::from_handle(source));
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b"\n}\0"));
        let mut result = DirectHandle::<String>::new();
        if IncrementalStringBuilder::finish(builder, ShouldThrow::DontThrow).to_handle(&raw mut result) {
            return Handle::from_handle::<String>(indirect_handle_with_isolate::<String>(result, isolate));
        }
        // This should be extremely rare (only when {source} is close to
        // String::MAX_LENGTH), but it is reachable.
        Handle::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"<too long to print>".as_ptr(),
            AllocationType::Young,
        ))
    }

    /// Source size of this function.
    pub unsafe fn source_size(this: *mut Self) -> i32 {
        Self::end_position(this).wrapping_sub(Self::start_position(this))
    }
}

/// Output the source code without any allocation in the heap.
pub unsafe fn print_source_code_of(os: *mut ostream, v: *const SourceCodeOf) -> *mut ostream {
    let s = (*v).value;
    // For some native functions there is no source.
    if !SharedFunctionInfo::has_source_code(s.arrow()) {
        return print_str(os, c"<No Source>".as_ptr());
    }
    // Get the source for the script which this function came from.
    // Don't use Cast<String> because we don't want more assertion errors while
    // we are already creating a stack dump.
    let script_source = unchecked_cast_union_3::<Union<String, Undefined>, Tagged<String>>(Script::source(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(s.arrow())).arrow(),
    ));
    if !SharedFunctionInfo::is_toplevel(s.arrow()) {
        print_str(os, c"function ".as_ptr());
        let name = SharedFunctionInfo::name(s.arrow());
        if String::length(name.arrow()) > 0 {
            String::print_uc16(name.arrow(), os, 0, -1);
        }
    }
    let len = SharedFunctionInfo::end_position(s.arrow()).wrapping_sub(SharedFunctionInfo::start_position(s.arrow()));
    if len <= (*v).max_length || (*v).max_length < 0 {
        String::print_uc16(
            script_source.arrow(),
            os,
            SharedFunctionInfo::start_position(s.arrow()),
            SharedFunctionInfo::end_position(s.arrow()),
        );
        os
    } else {
        String::print_uc16(
            script_source.arrow(),
            os,
            SharedFunctionInfo::start_position(s.arrow()),
            SharedFunctionInfo::start_position(s.arrow()).wrapping_add((*v).max_length),
        );
        print_str(os, c"...\n".as_ptr())
    }
}

impl SharedFunctionInfo {
    /// Disable (further) attempted optimization of all functions sharing this
    /// shared function info.
    pub unsafe fn disable_optimization(this: *mut Self, isolate: *mut Isolate, reason: BailoutReason) {
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_disabled_optimization_reason(reason), RELAXED_STORE);
        // Code should be the lazy compilation stub or else interpreted.
        Logger::code_disable_opt_event(
            Isolate::logger(isolate),
            direct_handle_tagged::<Tagged<AbstractCode>, AbstractCode>(Self::abstract_code(this, isolate), isolate),
            direct_handle_tagged::<Tagged<Self>, Self>(<Tagged<Self>>::from_ptr(this), isolate),
        );
        if V8_FLAGS.trace_opt.to_bool() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
            print_f_io_file(
                CodeTracerScope::file(&raw const scope),
                c"[disabled optimization for ".as_ptr(),
                rt::va!(),
            );
            short_print(
                TaggedObject::from_heap_object(this as *const HeapObject),
                CodeTracerScope::file(&raw const scope),
            );
            print_f_io_file(
                CodeTracerScope::file(&raw const scope),
                c", reason: %s]\n".as_ptr(),
                rt::va!(get_bailout_reason(reason)),
            );
        }
    }

    pub unsafe fn create_and_set_uncompiled_data_isolate(isolate: *mut Isolate, lit: *mut FunctionLiteral) {
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data = ProducedPreparseData::serialize(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_with_preparse_data_and_job(
                    FactoryBase::<Factory>::new_uncompiled_data_with_preparse_data_and_job::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name_isolate(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle::<PreparseData>::from_handle(preparse_data),
                    ),
                )
            } else {
                DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_with_preparse_data(
                    FactoryBase::<Factory>::new_uncompiled_data_with_preparse_data::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name_isolate(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle::<PreparseData>::from_handle(preparse_data),
                    ),
                )
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data_with_job(
                FactoryBase::<Factory>::new_uncompiled_data_without_preparse_data_with_job::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name_isolate(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            )
        } else {
            DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data(
                FactoryBase::<Factory>::new_uncompiled_data_without_preparse_data::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name_isolate(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            )
        };
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).arrow().arrow(),
            data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn create_and_set_uncompiled_data_local_isolate(isolate: *mut LocalIsolate, lit: *mut FunctionLiteral) {
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data = ProducedPreparseData::serialize_local_isolate(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_with_preparse_data_and_job(
                    FactoryBase::<LocalFactory>::new_uncompiled_data_with_preparse_data_and_job::<LocalIsolate>(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle::<PreparseData>::from_handle(preparse_data),
                    ),
                )
            } else {
                DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_with_preparse_data(
                    FactoryBase::<LocalFactory>::new_uncompiled_data_with_preparse_data::<LocalIsolate>(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle::<PreparseData>::from_handle(preparse_data),
                    ),
                )
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data_with_job(
                FactoryBase::<LocalFactory>::new_uncompiled_data_without_preparse_data_with_job::<LocalIsolate>(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            )
        } else {
            DirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data(
                FactoryBase::<LocalFactory>::new_uncompiled_data_without_preparse_data::<LocalIsolate>(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    DirectHandle::<String>::from_handle(FunctionLiteral::get_inferred_name(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            )
        };
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).arrow().arrow(),
            data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

rt::forward!(SharedFunctionInfo as CreateAndSetUncompiledData<Isolate>: create_and_set_uncompiled_data(isolate: *mut Isolate, lit: *mut FunctionLiteral) = Self::create_and_set_uncompiled_data_isolate);
rt::forward!(SharedFunctionInfo as CreateAndSetUncompiledData<LocalIsolate>: create_and_set_uncompiled_data(isolate: *mut LocalIsolate, lit: *mut FunctionLiteral) = Self::create_and_set_uncompiled_data_local_isolate);

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn get_property_estimate_from_literal(this: *mut Self, literal: *mut FunctionLiteral) -> u16 {
        let mut estimate = FunctionLiteral::expected_property_count(literal);
        // If this is a class constructor, we may have already parsed fields.
        if Self::is_class_constructor(this) {
            estimate = estimate.wrapping_add(Self::expected_nof_properties(this) as i32);
        }
        estimate as u16
    }

    /// Updates the expected number of properties based on estimate from parser.
    pub unsafe fn update_expected_nof_properties_from_estimate(this: *mut Self, literal: *mut FunctionLiteral) {
        // Limit actual estimate to fit in a 8 bit field, we will never allocate
        // more than this in any case.
        const { assert!(JSObject::MAX_IN_OBJECT_PROPERTIES <= MAX_UINT8) };
        let estimate = Self::get_property_estimate_from_literal(this, literal) as i32;
        Self::set_expected_nof_properties(this, estimate.min(MAX_UINT8) as u8);
    }

    pub unsafe fn update_and_finalize_expected_nof_properties_from_estimate(
        this: *mut Self,
        literal: *mut FunctionLiteral,
    ) {
        if Self::are_properties_final(this) {
            return;
        }
        let mut estimate = Self::get_property_estimate_from_literal(this, literal) as i32;
        // If no properties are added in the constructor, they are more likely
        // to be added later.
        if estimate == 0 {
            estimate = 2;
        }
        // Limit actual estimate to fit in a 8 bit field, we will never allocate
        // more than this in any case.
        const { assert!(JSObject::MAX_IN_OBJECT_PROPERTIES <= MAX_UINT8) };
        estimate = estimate.min(MAX_UINT8);
        Self::set_expected_nof_properties(this, estimate as u8);
        Self::set_are_properties_final(this, true);
    }

    /// Sets the FunctionTokenOffset field based on the given token position and
    /// start position.
    pub unsafe fn set_function_token_position(this: *mut Self, function_token_position: i32, start_position: i32) {
        let mut offset: i32 = if function_token_position == NO_SOURCE_POSITION {
            0
        } else {
            start_position.wrapping_sub(function_token_position)
        };
        if offset > Self::MAXIMUM_FUNCTION_TOKEN_OFFSET {
            offset = Self::FUNCTION_TOKEN_OUT_OF_RANGE as i32;
        }
        Self::set_raw_function_token_offset(this, offset as u16);
    }

    pub unsafe fn start_position(this: *const Self) -> i32 {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut info)
        {
            return ScopeInfo::start_position(info.arrow());
        }
        let isolate = get_current_isolate_for_sandbox();
        if Self::has_uncompiled_data(this, isolate) {
            // Works with or without scope.
            return UncompiledData::start_position(Self::uncompiled_data(this, isolate).arrow());
        }
        if Self::is_api_function(this) {
            return 0;
        }
        if Self::has_builtin_id(this) {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID CompileLazy. Since the source positions are not
            // known at this point, we return NO_SOURCE_POSITION. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if Self::builtin_id(this) == builtin::CompileLazy {
                return NO_SOURCE_POSITION;
            }
            return 0;
        }
        if Self::has_wasm_exported_function_data(this, isolate) {
            let instance_data =
                WasmExportedFunctionData::instance_data(Self::wasm_exported_function_data(this).arrow());
            let func_index = WasmExportedFunctionData::function_index(Self::wasm_exported_function_data(this).arrow());
            let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*WasmTrustedInstanceData::module(instance_data.arrow())).functions,
                func_index as usize,
            );
            return (*function).code.offset() as i32;
        }
        NO_SOURCE_POSITION
    }

    pub unsafe fn end_position(this: *const Self) -> i32 {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<
            Union3<Smi, String, ScopeInfo>,
            TaggedObject,
            Tagged<ScopeInfo>,
            ScopeInfo,
            CastTraitsScopeInfo,
            (),
        >(Self::name_or_scope_info(this, ACQUIRE_LOAD), &raw mut info)
        {
            return ScopeInfo::end_position(info.arrow());
        }
        let isolate = get_current_isolate_for_sandbox();
        if Self::has_uncompiled_data(this, isolate) {
            // Works with or without scope.
            return UncompiledData::end_position(Self::uncompiled_data(this, isolate).arrow());
        }
        if Self::is_api_function(this) {
            return 0;
        }
        if Self::has_builtin_id(this) {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID CompileLazy. Since the source positions are not
            // known at this point, we return NO_SOURCE_POSITION. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if Self::builtin_id(this) == builtin::CompileLazy {
                return NO_SOURCE_POSITION;
            }
            return 0;
        }
        if Self::has_wasm_exported_function_data(this, isolate) {
            let instance_data =
                WasmExportedFunctionData::instance_data(Self::wasm_exported_function_data(this).arrow());
            let func_index = WasmExportedFunctionData::function_index(Self::wasm_exported_function_data(this).arrow());
            let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*WasmTrustedInstanceData::module(instance_data.arrow())).functions,
                func_index as usize,
            );
            return (*function).code.end_offset() as i32;
        }
        NO_SOURCE_POSITION
    }

    pub unsafe fn cached_tiering_decision(this: *mut Self) -> CachedTieringDecision {
        Self::flags2(this).cached_tiering_decision()
    }

    pub unsafe fn set_cached_tiering_decision(this: *mut Self, decision: CachedTieringDecision) {
        Self::set_flags2(this, Self::flags2(this).with_cached_tiering_decision(decision));
    }

    pub unsafe fn ensure_bytecode_array_available(
        isolate: *mut Isolate,
        shared_info: Handle<Self>,
        is_compiled_scope: *mut IsCompiledScope,
        flag: CreateSourcePositions,
    ) {
        if !Self::has_bytecode_array(shared_info.arrow().arrow()) {
            if !Compiler::compile_shared_function_info(
                isolate,
                shared_info,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope,
                flag,
            ) {
                fatal!(c"Failed to compile shared info that was already compiled before");
            }
        } else {
            IsCompiledScope::assign_move(
                is_compiled_scope,
                &mut Self::is_compiled_scope_isolate(shared_info.arrow().arrow(), isolate),
            );
        }
    }

    pub unsafe fn ensure_source_positions_available(mut isolate: *mut Isolate, shared_info: DirectHandle<Self>) {
        if Self::can_collect_source_position(shared_info.arrow().arrow().arrow(), isolate) {
            rt::scoped!(OptionalExceptionScope, exception_scope = OptionalExceptionScope::new());
            if Isolate::has_exception(isolate) {
                OptionalExceptionScope::emplace::<Isolate>(&raw mut exception_scope, &raw mut isolate);
            }
            Compiler::collect_source_positions(isolate, shared_info);
        }
    }

    /// Sets the bytecode in {shared}'s DebugInfo as the bytecode to
    /// be returned by following calls to get_active_bytecode_array. Stores a
    /// reference to the original bytecode in the DebugInfo.
    pub unsafe fn install_debug_bytecode(shared: DirectHandle<Self>, isolate: *mut Isolate) {
        let original_bytecode_array = DirectHandle::<BytecodeArray>::with_object(
            Self::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), isolate),
            isolate,
        );
        let debug_bytecode_array = Factory::copy_bytecode_array(Isolate::factory(isolate), original_bytecode_array);
        {
            let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
            let debug_info = Self::get_debug_info(shared.arrow().arrow().arrow(), isolate);
            DebugInfo::set_original_bytecode_array(
                debug_info.arrow(),
                original_bytecode_array.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            DebugInfo::set_debug_bytecode_array(
                debug_info.arrow(),
                debug_bytecode_array.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Self::set_active_bytecode_array(
                shared.arrow().arrow().arrow(),
                debug_bytecode_array.deref(),
                IsolateForSandbox::new::<Isolate>(isolate),
            );
        }
    }

    /// Removes the debug bytecode and restores the original bytecode to be
    /// returned by following calls to get_active_bytecode_array.
    pub unsafe fn uninstall_debug_bytecode(shared: Tagged<Self>, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
        let debug_info = Self::get_debug_info(shared.arrow(), isolate);
        let original_bytecode_array = DebugInfo::original_bytecode_array_isolate(debug_info.arrow(), isolate);
        Self::set_active_bytecode_array(
            shared.arrow(),
            original_bytecode_array,
            IsolateForSandbox::new::<Isolate>(isolate),
        );
        DebugInfo::clear_original_bytecode_array(debug_info.arrow());
        DebugInfo::clear_debug_bytecode_array(debug_info.arrow());
    }

    pub unsafe fn ensure_old_for_testing(sfi: Tagged<Self>) { Self::set_age(sfi.arrow(), Self::MAX_AGE); }
}

pub unsafe fn print_shared_function_info_inlineability(
    os: *mut ostream,
    i: SharedFunctionInfoInlineability,
) -> *mut ostream {
    match i {
        SharedFunctionInfoInlineability::HasNoScript => {
            print_str(os, c"has no script".as_ptr());
        }
        SharedFunctionInfoInlineability::NeedsBinaryCoverage => {
            print_str(os, c"needs binary coverage".as_ptr());
        }
        SharedFunctionInfoInlineability::IsBuiltin => {
            print_str(os, c"is builtin".as_ptr());
        }
        SharedFunctionInfoInlineability::IsNotUserCode => {
            print_str(os, c"is not user code".as_ptr());
        }
        SharedFunctionInfoInlineability::HasNoBytecode => {
            print_str(os, c"has no bytecode".as_ptr());
        }
        SharedFunctionInfoInlineability::ExceedsBytecodeLimit => {
            print_str(os, c"exceeds bytecode limit".as_ptr());
        }
        SharedFunctionInfoInlineability::MayContainBreakPoints => {
            print_str(os, c"may contain breakpoints".as_ptr());
        }
        SharedFunctionInfoInlineability::HasOptimizationDisabled => {
            print_str(os, c"has optimization disabled".as_ptr());
        }
        SharedFunctionInfoInlineability::IsInlineable => {
            print_str(os, c"is inlineable (!)".as_ptr());
        }
    }
    os
}

rt::forward!(*mut ostream as PrintOpcode<SharedFunctionInfoInlineability>: print_opcode(os: Self, i: SharedFunctionInfoInlineability) -> Self = print_shared_function_info_inlineability);

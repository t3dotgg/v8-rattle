// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/shared-function-info-inl.h, src/objects/shared-function-info.cc, src/objects/shared-function-info.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicSharedFunctionInfoFlags, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::function_7;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::{OptionalExceptionScope, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12,
    BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24,
    BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29,
    BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BitField,
};
use crate::src::base::logging::{check, fatal, unreachable, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{
    AllowAllocation, ClearRecordedSlots, CreateSourcePositions, InvalidateExternalPointerSlots, InvalidateRecordedSlots,
};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{
    BailoutReason, get_bailout_reason, is_terminal_bailout_reason, is_terminal_bailout_reason_for_maglev,
    is_terminal_bailout_reason_for_turbofan,
};
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, BYTE_SIZE, CachedTieringDecision, FUNCTION_LITERAL_ID_TOP_LEVEL,
    HeapObjectReferenceType, INVALID_INFO_ID, LANGUAGE_MODE_SIZE, LanguageMode, MAX_UINT16, MAX_UINT8,
    NO_SOURCE_POSITION, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
    ShouldThrow, TAGGED_SIZE, construct_language_mode, is_sloppy, is_strict, js_parameter_count,
    kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots,
};
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::hashing::hash_combine;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsImplUnionBytecodeArray, cast, is_2, sbx_cast, sbx_cast_union, trusted_cast, try_cast, try_cast_tagged,
    try_cast_tagged_union, unchecked_cast_union_3,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakFixedArray};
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
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, CastTraitsCode, CastTraitsInterpreterData, CastTraitsTrustedObject,
    CastTraitsUncompiledData, CastTraitsUncompiledDataWithPreparseData, Object, WriteBarrierMode, short_print,
};
use crate::src::objects::oddball::Undefined;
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
use crate::src::objects::union::{Union, Union3, Union4};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq};
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::{ReadMaybeEmptyTrustedPointerField, TrustedPointerField, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::SFI_TRUSTED_DATA_TRUSTED_POINTER_RANGE;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{passes_filter, printf_io_file};
use crate::src::wasm::wasm_objects::{
    OnResume, WasmCapiFunctionData, WasmExportedFunction, WasmExportedFunctionData, WasmFunctionData, WasmResumeData,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::MAX_INT, src::heap::heap::HeapState,
    src::objects::heap_object::is_bytecode_array_heap_object, src::objects::heap_object::is_code_heap_object,
    src::objects::heap_object::is_interpreter_data_heap_object, src::objects::heap_object::is_scope_info_heap_object,
    src::objects::heap_object::is_uncompiled_data_heap_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseData {
    pub base: HeapObject,
    pub data_length: i32,
    pub children_length: i32,
    pub flexible_array_member_data: [i8; 0],
}

rt::derives!(PreparseData, base: HeapObject);

impl PreparseData {
    #[inline]
    pub unsafe fn data_length(&self) -> i32 { self.data_length }

    #[inline]
    pub unsafe fn children_length(&self) -> i32 { self.children_length }

    #[inline]
    pub unsafe fn children_offset_in_data(data_length: i32) -> i32 {
        round_up_value_i32(data_length * BYTE_SIZE, TAGGED_SIZE as isize)
    }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<u8> { self.data_and_children_mut().cast() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data_and_children().cast() }

    #[inline]
    pub unsafe fn children_mut(&self) -> Ptr<TaggedMember<Self>> {
        self.data_and_children_mut()
            .cast::<i8>()
            .offset(Self::children_offset_in_data(self.data_length()) as isize)
            .cast()
    }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<TaggedMember<Self>> {
        self.data_and_children().cast::<i8>().offset(Self::children_offset_in_data(self.data_length()) as isize).cast()
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data_and_children(&self) -> Ptr<[i8; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn data_and_children_mut(&self) -> Ptr<[i8; 0]> { self.flexible_array_member_data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledData {
    pub base: ExposedTrustedObject,
    pub inferred_name: TaggedMember<String>,
    pub start_position: i32,
    pub end_position: i32,
}

rt::derives!(UncompiledData, base: ExposedTrustedObject);

impl UncompiledData {
    #[inline]
    pub unsafe fn start_position(&self) -> i32 { self.start_position }

    #[inline]
    pub unsafe fn set_start_position(&self, value: i32) { self.m().start_position = value; }

    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.end_position }

    #[inline]
    pub unsafe fn set_end_position(&self, value: i32) { self.m().end_position = value; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseData {
    pub base: UncompiledData,
}

rt::derives!(UncompiledDataWithoutPreparseData, base: UncompiledData);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseData {
    pub base: UncompiledData,
    pub preparse_data: TaggedMember<PreparseData>,
}

rt::derives!(UncompiledDataWithPreparseData, base: UncompiledData);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataWithJob {
    pub base: UncompiledDataWithoutPreparseData,
    pub job_bytes: [u8; 8],
}

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline(always)]
    pub unsafe fn job_value(&self) -> Ptr<usize> { Ptr::new(&raw const self.job_bytes as *mut usize) }
}

rt::derives!(UncompiledDataWithoutPreparseDataWithJob, base: UncompiledDataWithoutPreparseData);

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn job(&self) -> usize { self.job_value().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(&self, value: usize) { self.job_value().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataAndJob {
    pub base: UncompiledDataWithPreparseData,
    pub job_bytes: [u8; 8],
}

impl UncompiledDataWithPreparseDataAndJob {
    #[inline(always)]
    pub unsafe fn job_value(&self) -> Ptr<usize> { Ptr::new(&raw const self.job_bytes as *mut usize) }
}

rt::derives!(UncompiledDataWithPreparseDataAndJob, base: UncompiledDataWithPreparseData);

impl UncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn job(&self) -> usize { self.job_value().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(&self, value: usize) { self.job_value().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterData {
    pub base: ExposedTrustedObject,
    pub bytecode_array: TaggedMember<BytecodeArray, TrustedSpaceCompressionScheme>,
    pub interpreter_trampoline: TaggedMember<Code, TrustedSpaceCompressionScheme>,
}

rt::derives!(InterpreterData, base: ExposedTrustedObject);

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
    pub function_literal_id: atomic<i32, __atomic_base<i32>>,
    pub unique_id: i32,
    pub age: atomic<u16, __atomic_base<u16>>,
    pub feedback_slot: atomic<u16, __atomic_base<u16>>,
}

rt::derives!(SharedFunctionInfo, base: HeapObject);
const _: () = assert!(
    SharedFunctionInfo::MAXIMUM_FUNCTION_TOKEN_OFFSET + 1 == SharedFunctionInfo::FUNCTION_TOKEN_OUT_OF_RANGE as i32
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFlags {
    pub base: BitFieldGroup<SharedFunctionInfoFlags, u32>,
}

rt::derives!(SharedFunctionInfoFlags, base: BitFieldGroup<SharedFunctionInfoFlags, u32>);

impl SharedFunctionInfoFlags {
    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.get::<FunctionKind, 0, 5, { <BitField<FunctionKind, 0, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_0 }, 0>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.with::<FunctionKind, 0, 5, { <BitField<FunctionKind, 0, 5>>::MASK_FUNCTION_KIND }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool { self.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_strict(self, value: bool) -> Self {
        self.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_class_constructor(self) -> bool {
        self.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_class_constructor(self, value: bool) -> Self {
        self.with::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_map_index(self) -> u32 {
        self.get::<u32, 13, 5, { BitField::<u32, 13, 5, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_13 }, 0>()
    }

    #[inline]
    pub unsafe fn with_function_map_index(self, value: u32) -> Self {
        self.with::<u32, 13, 5, { BitField::<u32, 13, 5, u32>::MASK_U32 }, { BitField::<u32, 13, 5, u32>::MAX }, { BIT_FIELD_SHIFT_13 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn disabled_optimization_reason(self) -> BailoutReason { self.get::<BailoutReason, 18, 4, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_disabled_optimization_reason(self, value: BailoutReason) -> Self {
        self.with::<BailoutReason, 18, 4, { <BitField<BailoutReason, 18, 4>>::MASK_BAILOUT_REASON }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn construct_as_builtin(self) -> bool {
        self.get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_construct_as_builtin(self, value: bool) -> Self {
        self.with::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }, 0, 0>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFlags2 {
    pub base: BitFieldGroup<SharedFunctionInfoFlags2, u8>,
}

rt::derives!(SharedFunctionInfoFlags2, base: BitFieldGroup<SharedFunctionInfoFlags2, u8>);

impl SharedFunctionInfoFlags2 {
    #[inline]
    pub unsafe fn cached_tiering_decision(self) -> CachedTieringDecision {
        self.get::<CachedTieringDecision, 4, 3, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_cached_tiering_decision(self, value: CachedTieringDecision) -> Self {
        self.with::<CachedTieringDecision, 4, 3, 0, 0, 0, { BitField::<CachedTieringDecision, 4, 3, u8>::MASK_CACHED_TIERING_DECISION }, 0>(value)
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
    pub unsafe fn original(&self) -> Ptr<Tagged<BytecodeArray>> {
        Ptr::new(&raw const self.original_bytes as *mut Tagged<BytecodeArray>)
    }

    #[inline(always)]
    pub unsafe fn active(&self) -> Ptr<Tagged<BytecodeArray>> {
        Ptr::new(&raw const self.active_bytes as *mut Tagged<BytecodeArray>)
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
    pub infos: Handle_2<WeakFixedArray>,
    pub index: u32,
}

impl SharedFunctionInfoFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl SharedFunctionInfoFlags2 {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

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

rt::derives!(SharedFunctionInfoWrapper, base: TrustedObject);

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().retain_code = other.retain_code;
        self.m().is_compiled = other.is_compiled;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { retain_code: MaybeHandle::new(), is_compiled: false } }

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

rt::derives!(OnHeapBasicBlockProfilerData, base: HeapObject);

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

impl PreparseData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, data_length: i32, children_length: i32) {
        HeapObject::construct(self, witness.roots().preparse_data_map());
        self.m().data_length = data_length;
        self.m().children_length = children_length;
        rt::dcheck!(0 <= data_length);
        rt::dcheck!(0 <= children_length);
        memset_tagged_slot_base(
            CompressedObjectSlot::from_tagged_impl(self.children_mut().cast()).base,
            TaggedUnion::from_tagged_read_only(witness.roots().null_value()),
            children_length as usize,
        );
        self.clear_padding();
    }

    #[inline]
    pub unsafe fn size_for(data_length: i32, children_length: i32) -> i32 {
        Self::offset_of_data_start()
            .wrapping_add(Self::children_offset_in_data(data_length))
            .wrapping_add(children_length.wrapping_mul(size_of::<TaggedMember<Self>>() as i32))
    }

    #[inline]
    pub unsafe fn children_start_offset(&self) -> i32 {
        Self::offset_of_data_start().wrapping_add(Self::children_offset_in_data(self.data_length()))
    }

    /// Clear uninitialized padding space.
    #[inline]
    pub unsafe fn clear_padding(&self) {
        let data_end_offset = self.data_length().wrapping_mul(size_of::<u8>() as i32);
        let padding_size = Self::children_offset_in_data(self.data_length()).wrapping_sub(data_end_offset);
        rt::dcheck!(0 <= padding_size);
        if padding_size == 0 {
            return;
        }
        rt::memset(
            self.data_and_children_mut().cast::<i8>().offset(data_end_offset as isize).cast::<rt::c_void>(),
            0i32,
            padding_size as usize,
        );
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, data_length());
    pub unsafe fn get(&self, index: i32) -> u8 { *self.data().offset(index as isize) }

    #[inline]
    pub unsafe fn copy_in(&self, index: i32, buffer: Ptr<u8>, length: i32) {
        rt::dcheck!(
            index >= 0 && length >= 0 && length <= MAX_INT - index && index.wrapping_add(length) <= self.data_length()
        );
        rt::memcpy(
            self.data_mut().offset(index as isize).cast::<rt::c_void>(),
            buffer.cast::<rt::c_void>(),
            length as usize,
        );
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, children_length());
    pub unsafe fn get_child(&self, index: i32) -> Tagged<Self> {
        self.children().offset(index as isize).relaxed_load::<Tagged<Self>>()
    }

    #[inline]
    pub unsafe fn set_child(&self, index: i32, value: Tagged<Self>, mode: WriteBarrierMode) {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.children_length());
        self.children_mut().offset(index as isize).relaxed_store(self.p().cast(), value, mode);
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn inferred_name(&self) -> Tagged<String> { self.inferred_name.load() }

    #[inline]
    pub unsafe fn set_inferred_name(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.inferred_name.store(self.base.base.base.p(), value, mode);
    }
}

impl UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn preparse_data(&self) -> Tagged<PreparseData> { self.preparse_data.load() }

    #[inline]
    pub unsafe fn set_preparse_data(&self, value: Tagged<PreparseData>, mode: WriteBarrierMode) {
        self.preparse_data.store(self.base.base.base.base.p(), value, mode);
    }
}

impl InterpreterData {
    #[inline]
    // DCHECK(has_bytecode_array());
    pub unsafe fn bytecode_array(&self) -> Tagged<BytecodeArray> { self.bytecode_array.load() }

    #[inline]
    pub unsafe fn set_bytecode_array(&self, value: Tagged<BytecodeArray>, mode: WriteBarrierMode) {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(this));
        self.bytecode_array.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK(has_interpreter_trampoline());
    pub unsafe fn interpreter_trampoline(&self) -> Tagged<Code> { self.interpreter_trampoline.load() }

    #[inline]
    pub unsafe fn set_interpreter_trampoline(&self, value: Tagged<Code>, mode: WriteBarrierMode) {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(this));
        self.interpreter_trampoline.store(self.base.base.base.p(), value, mode);
    }
}

impl SharedFunctionInfo {
    /// [name_or_scope_info]: Function name string, NO_SHARED_NAME_SENTINEL or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn name_or_scope_info(&self, p1: AcquireLoadTag) -> TaggedUnionString {
        self.name_or_scope_info.acquire_load::<TaggedUnionString>()
    }

    /// [name_or_scope_info]: Function name string, NO_SHARED_NAME_SENTINEL or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn set_name_or_scope_info(&self, value: TaggedUnionString, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        self.name_or_scope_info.release_store(self.p().cast(), value, mode);
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn script_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> TaggedHeapObject {
        self.script.acquire_load::<TaggedHeapObject>()
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn set_script(&self, value: TaggedHeapObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        self.script.release_store(self.p().cast(), value, mode);
    }

    /// Use `raw_script` if deserialization of this SharedFunctionInfo may still
    /// be in progress and thus the `script` field still equal to
    /// Smi::uninitialized_deserialization_value.
    #[inline]
    pub unsafe fn raw_script(&self, p1: AcquireLoadTag) -> TaggedObject {
        TaggedObject::from_tagged_impl(self.script.acquire_load::<TaggedHeapObject>().base)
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
    pub unsafe fn set_trusted_data(&self, value: Tagged<ExposedTrustedObject>, mode: WriteBarrierMode) {
        self.trusted_function_data.release_store::<8, 13>(self.p().cast(), value, mode);
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the untrusted data field. Using -1 here as cleared data
        // value allows has_builtin_id to become quite simple, as it can just check if
        // the untrusted data is a Smi containing a valid builtin ID.
        let cleared_untrusted_function_data_value: i32 = -1;
        const { assert!(u32::MAX >= crate::builtin_definitions::COUNT as u32) };
        self.untrusted_function_data.release_store(
            self.p().cast(),
            TaggedObject::from_tagged_impl(Smi::from_int(cleared_untrusted_function_data_value).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_untrusted_data(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.untrusted_function_data.release_store(self.p().cast(), value, mode);
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the trusted data field.
        self.trusted_function_data.clear(self.p().cast());
    }

    #[inline]
    pub unsafe fn has_trusted_data(&self) -> bool { !self.trusted_function_data.is_empty() }

    /// Some code may encounter unreachable unusable objects and needs to skip
    /// over them without crashing.
    /// If we end up needing to check for this condition in many places, it might
    /// be easier to instead clear the trusted pointer of these SFIs as they are
    /// anyway unusable (and should always be unreachable as well).
    #[inline]
    pub unsafe fn has_unpublished_trusted_data(&self, isolate: IsolateForSandbox) -> bool {
        self.trusted_function_data.is_unpublished(isolate)
    }

    /// Helper function for use when a specific data type is expected.
    #[inline]
    pub unsafe fn get_trusted_data_as<T: Copy>(&self, isolate: IsolateForSandbox) -> Tagged<T>
    where
        TrustedPointerField: ReadMaybeEmptyTrustedPointerField<T>,
    {
        cast::<T, T, _, _>(TrustedPointerField::read_trusted_pointer_field::<T>(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            offset_of!(Self, trusted_function_data),
            isolate,
            ACQUIRE_LOAD,
        ))
    }

    pub unsafe fn are_source_positions_available<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> bool
    where
        Self: GetBytecodeArray<IsolateT>,
    {
        if V8_FLAGS.enable_lazy_source_positions.to_value() {
            return !self.has_bytecode_array()
                || <Self as GetBytecodeArray<IsolateT>>::get_bytecode_array(self, isolate).has_source_position_table();
        }
        true
    }

    /// Initialize a SharedFunctionInfo from a parsed or preparsed function
    /// literal.
    pub unsafe fn init_from_function_literal<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        lit: Ptr<FunctionLiteral>,
        is_toplevel: bool,
    ) where
        Self: CreateAndSetUncompiledData<IsolateT>,
    {
        // DCHECK(!is_scope_info(lit->shared_function_info()->name_or_scope_info(ACQUIRE_LOAD)));
        let raw_sfi = lit.shared_function_info().deref();
        // DCHECK_EQ(raw_sfi->function_literal_id(RELAXED_LOAD), lit->function_literal_id());
        // When adding fields here, make sure DeclarationScope::analyze_partially is
        // updated accordingly.
        raw_sfi.set_internal_formal_parameter_count(js_parameter_count(lit.parameter_count()));
        raw_sfi.set_function_token_position(lit.function_token_position(), lit.start_position());
        raw_sfi.set_syntax_kind(lit.syntax_kind());
        raw_sfi.set_allows_lazy_compilation(lit.allows_lazy_compilation());
        raw_sfi.set_language_mode(lit.language_mode());
        // FunctionKind must have already been set.
        // DCHECK(lit->kind() == raw_sfi->kind());
        // DCHECK_IMPLIES(lit->requires_instance_members_initializer(), is_class_constructor(lit->kind()));
        raw_sfi.set_requires_instance_members_initializer(lit.requires_instance_members_initializer());
        // DCHECK_IMPLIES(lit->class_scope_has_private_brand(), is_class_constructor(lit->kind()));
        raw_sfi.set_class_scope_has_private_brand(lit.class_scope_has_private_brand());
        // DCHECK_IMPLIES(lit->has_static_private_methods_or_accessors(), is_class_constructor(lit->kind()));
        raw_sfi.set_has_static_private_methods_or_accessors(lit.has_static_private_methods_or_accessors());
        raw_sfi.set_is_hoisted_in_context(lit.scope().is_hoisted_in_context());
        // DCHECK_IMPLIES(lit->scope()->class_initializer_allows_await(), is_class_initializer_function(lit->kind()));
        raw_sfi.set_class_initializer_allows_await(lit.scope().class_initializer_allows_await());
        raw_sfi.set_is_toplevel(is_toplevel);
        // DCHECK(is_the_hole(raw_sfi->outer_scope_info()));
        let outer_scope = lit.scope().get_outer_scope_with_context();
        if !outer_scope.is_null() {
            raw_sfi.set_outer_scope_info(
                TaggedUnion::from_tagged(outer_scope.scope_info().deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            raw_sfi.set_private_name_lookup_skips_outer_class(lit.scope().private_name_lookup_skips_outer_class());
        }
        if lit.scope().from_scope_info() {
            raw_sfi.set_scope_info(lit.scope().scope_info().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        raw_sfi.set_length(lit.function_length() as u16);
        // For lazy parsed functions, the following flags will be inaccurate since
        // we don't have the information yet. They're set later in
        // update_shared_function_flags_after_compilation (compiler.cc), when the
        // function is really parsed and compiled.
        if lit.should_eager_compile() {
            raw_sfi.set_has_duplicate_parameters(lit.has_duplicate_parameters());
            raw_sfi.update_and_finalize_expected_nof_properties_from_estimate(lit);
            // DCHECK_NULL(lit->produced_preparse_data());
            // If we're about to eager compile, we'll have the function literal
            // available, so there's no need to wastefully allocate an uncompiled
            // data.
            return;
        }
        raw_sfi.update_expected_nof_properties_from_estimate(lit);
        <Self as CreateAndSetUncompiledData<IsolateT>>::create_and_set_uncompiled_data(isolate, lit);
    }

    #[inline]
    pub unsafe fn get_untrusted_data(&self) -> TaggedObject {
        self.untrusted_function_data.acquire_load::<TaggedObject>()
    }

    /// TODO(jgruber): Remove these overloads and pass the ACQUIRE_LOAD tag
    /// explicitly.
    #[inline]
    pub unsafe fn script(&self) -> TaggedHeapObject { self.script_with_acquire_load_tag(ACQUIRE_LOAD) }

    #[inline]
    pub unsafe fn has_script(&self, tag: AcquireLoadTag) -> bool {
        is_script_heap_object(self.script_with_acquire_load_tag(tag))
    }

    #[inline]
    pub unsafe fn outer_scope_info_or_feedback_metadata(
        &self,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        self.outer_scope_info_or_feedback_metadata.load_2()
    }

    #[inline]
    pub unsafe fn set_outer_scope_info_or_feedback_metadata(
        &self,
        value: TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        mode: WriteBarrierMode,
    ) {
        self.outer_scope_info_or_feedback_metadata.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// [outer scope info | feedback metadata] Shared storage for outer scope info
    /// (on uncompiled functions) and feedback metadata (on compiled functions).
    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata(
        &self,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        self.outer_scope_info_or_feedback_metadata()
    }

    /// [outer scope info | feedback metadata] Shared storage for outer scope info
    /// (on uncompiled functions) and feedback metadata (on compiled functions).
    #[inline]
    pub unsafe fn set_raw_outer_scope_info_or_feedback_metadata(
        &self,
        value: TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>,
        mode: WriteBarrierMode,
    ) {
        self.set_outer_scope_info_or_feedback_metadata(value, mode);
    }

    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>> {
        self.outer_scope_info_or_feedback_metadata
            .acquire_load::<TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>()
    }

    /// Primitive header accessors.
    #[inline]
    pub unsafe fn length(&self) -> u16 { self.length }

    #[inline]
    pub unsafe fn set_length(&self, value: u16) { self.m().length = value; }

    #[inline]
    pub unsafe fn formal_parameter_count(&self) -> u16 { self.formal_parameter_count }

    #[inline]
    pub unsafe fn set_formal_parameter_count(&self, value: u16) { self.m().formal_parameter_count = value; }

    #[inline]
    pub unsafe fn function_token_offset(&self) -> u16 { self.function_token_offset }

    #[inline]
    pub unsafe fn set_function_token_offset(&self, value: u16) { self.m().function_token_offset = value; }

    #[inline]
    pub unsafe fn expected_nof_properties(&self) -> u8 { self.expected_nof_properties }

    #[inline]
    pub unsafe fn set_expected_nof_properties(&self, value: u8) { self.m().expected_nof_properties = value; }

    #[inline]
    pub unsafe fn unique_id(&self) -> i32 { self.unique_id }

    #[inline]
    pub unsafe fn set_unique_id(&self, value: i32) { self.m().unique_id = value; }

    #[inline]
    pub unsafe fn feedback_slot(&self) -> u16 { self.feedback_slot.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn set_feedback_slot(&self, value: u16) { self.feedback_slot.store(value, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn internal_formal_parameter_count_with_receiver(&self) -> u16 {
        let param_count = self.formal_parameter_count();
        param_count
    }

    #[inline]
    pub unsafe fn is_sloppy_normal_js_function(&self) -> bool {
        // TODO(dcarney): Fix the empty scope and push this down into
        //                ScopeInfo::is_sloppy_normal_js_function.
        matches!(self.kind(), FunctionKind::NormalFunction) && is_sloppy(self.language_mode())
    }

    #[inline]
    // DCHECK_EQ(scope_info(ACQUIRE_LOAD)->scope_type(), ScopeType::FUNCTION_SCOPE);
    pub unsafe fn unused_parameter_bits(&self) -> u32 { self.scope_info_with_tag(ACQUIRE_LOAD).unused_parameter_bits() }

    #[inline]
    pub unsafe fn can_only_access_fixed_formal_parameters(&self) -> bool {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            info.p(),
        ) {
            return info.can_only_access_fixed_formal_parameters();
        }
        false
    }

    #[inline]
    pub unsafe fn internal_formal_parameter_count_without_receiver(&self) -> u16 {
        let param_count = self.formal_parameter_count();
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
    pub unsafe fn set_internal_formal_parameter_count(&self, value: i32) {
        rt::dcheck!(value == value as u16 as i32);
        rt::dcheck!(value >= kJSArgcReceiverSlots);
        self.set_formal_parameter_count(value as u16);
    }

    /// The offset of the 'function' token in the script source relative to the
    /// start position. Can return FUNCTION_TOKEN_OUT_OF_RANGE if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn raw_function_token_offset(&self) -> u16 { self.function_token_offset() }

    /// The offset of the 'function' token in the script source relative to the
    /// start position. Can return FUNCTION_TOKEN_OUT_OF_RANGE if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn set_raw_function_token_offset(&self, value: u16) { self.set_function_token_offset(value); }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn flags(&self, p1: RelaxedLoadTag) -> SharedFunctionInfoFlags {
        AtomicBaseFalse::<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>::load(
            &self.flags,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn set_flags(&self, value: SharedFunctionInfoFlags, p2: RelaxedStoreTag) {
        AtomicBaseFalse::<SharedFunctionInfoFlags, __cxx_atomic_base_impl<SharedFunctionInfoFlags>>::store(
            &self.flags,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn function_literal_id(&self, p1: RelaxedLoadTag) -> i32 {
        self.function_literal_id.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_function_literal_id(&self, value: i32, p2: RelaxedStoreTag) {
        self.function_literal_id.store(value, MEMORY_ORDER_RELAXED);
    }

    /// For ease of use of the BITFIELD macro.
    #[inline]
    pub unsafe fn relaxed_flags(&self) -> SharedFunctionInfoFlags { self.flags(RELAXED_LOAD) }

    #[inline]
    pub unsafe fn set_relaxed_flags(&self, flags: SharedFunctionInfoFlags) { self.set_flags(flags, RELAXED_STORE); }

    #[inline]
    pub unsafe fn flags2(&self) -> SharedFunctionInfoFlags2 { self.flags2 }

    #[inline]
    pub unsafe fn set_flags2(&self, value: SharedFunctionInfoFlags2) { self.m().flags2 = value; }

    /// Returns true if the function has shared name.
    #[inline]
    pub unsafe fn has_shared_name(&self) -> bool {
        let value = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(value) {
            return cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(value).has_shared_function_name();
        }
        value.ne(Self::NO_SHARED_NAME_SENTINEL.base)
    }

    /// [name]: Returns shared name if it exists or an empty string otherwise.
    #[inline]
    pub unsafe fn name(&self) -> Tagged<String> {
        if !self.has_shared_name() {
            return Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        let value = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(value) {
            if cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(value).has_function_name() {
                return cast::<String, Union<Smi, String>, _, _>(
                    cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(value).function_name(),
                );
            }
            return Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        cast::<String, Object, _, _>(value)
    }

    #[inline]
    pub unsafe fn set_name(&self, name: Tagged<String>) {
        let maybe_scope_info = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(maybe_scope_info)
                .set_function_name(TaggedUnion::from_tagged(name));
        } else {
            // DCHECK(IsString(maybe_scope_info) || maybe_scope_info == NO_SHARED_NAME_SENTINEL);
            self.set_name_or_scope_info(
                TaggedUnionString::from_tagged(name),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        self.update_function_map_index();
    }

    #[inline]
    pub unsafe fn needs_script_context(&self) -> bool {
        if !self.is_toplevel() {
            return false;
        }
        let info = self.scope_info_with_tag(ACQUIRE_LOAD);
        info.is_script_scope() && info.context_local_count() > 0
    }

    /// Get the abstract code associated with the function, which will either be
    /// a Code object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code(&self, isolate: Ptr<Isolate>) -> Tagged<AbstractCode> {
        // TODO(v8:11429): Decide if this return bytecode or baseline code, when the
        // latter is present.
        if self.has_bytecode_array() {
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(self.get_bytecode_array_isolate(isolate))
        } else {
            cast::<AbstractCode, Code, _, Tagged<AbstractCode>>(self.get_code(isolate))
        }
    }

    /// The position of the 'function' token in the script source. Can return
    /// NO_SOURCE_POSITION if raw_function_token_offset() returns
    /// FUNCTION_TOKEN_OUT_OF_RANGE.
    #[inline]
    pub unsafe fn function_token_position(&self) -> i32 {
        let offset = self.raw_function_token_offset() as i32;
        if offset == Self::FUNCTION_TOKEN_OUT_OF_RANGE as i32 {
            NO_SOURCE_POSITION
        } else {
            self.start_position().wrapping_sub(offset)
        }
    }
}

pub trait GetBytecodeArray<IsolateT>: Sized {
    unsafe fn get_bytecode_array(&self, isolate: Ptr<IsolateT>) -> Tagged<BytecodeArray>;
}

impl SharedFunctionInfo {
    /// Returns the first value that applies (see enum definition for the order).
    pub unsafe fn get_inlineability_isolate(
        &self,
        code_kind: CodeKind,
        isolate: Ptr<Isolate>,
    ) -> SharedFunctionInfoInlineability {
        if !is_script_heap_object(self.script()) {
            return SharedFunctionInfoInlineability::HasNoScript;
        }
        if isolate.is_precise_binary_code_coverage() && !self.has_reported_binary_coverage() {
            // We may miss invocations if this function is inlined.
            return SharedFunctionInfoInlineability::NeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if self.has_builtin_id() {
            return SharedFunctionInfoInlineability::IsBuiltin;
        }
        if !self.is_user_java_script() {
            return SharedFunctionInfoInlineability::IsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !self.has_bytecode_array() {
            return SharedFunctionInfoInlineability::HasNoBytecode;
        }
        if self.get_bytecode_array_isolate(isolate).length() > V8_FLAGS.max_inlined_bytecode_size.to_value() {
            return SharedFunctionInfoInlineability::ExceedsBytecodeLimit;
        }
        if self.has_break_info(isolate.get_main_thread_isolate_unsafe()) {
            return SharedFunctionInfoInlineability::MayContainBreakPoints;
        }
        if self.optimization_disabled(code_kind) {
            return SharedFunctionInfoInlineability::HasOptimizationDisabled;
        }
        SharedFunctionInfoInlineability::IsInlineable
    }

    pub unsafe fn get_inlineability_local_isolate(
        &self,
        code_kind: CodeKind,
        isolate: Ptr<LocalIsolate>,
    ) -> SharedFunctionInfoInlineability {
        if !is_script_heap_object(self.script()) {
            return SharedFunctionInfoInlineability::HasNoScript;
        }
        if isolate.is_precise_binary_code_coverage() && !self.has_reported_binary_coverage() {
            // We may miss invocations if this function is inlined.
            return SharedFunctionInfoInlineability::NeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if self.has_builtin_id() {
            return SharedFunctionInfoInlineability::IsBuiltin;
        }
        if !self.is_user_java_script() {
            return SharedFunctionInfoInlineability::IsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !self.has_bytecode_array() {
            return SharedFunctionInfoInlineability::HasNoBytecode;
        }
        if self.get_bytecode_array_local_isolate(isolate).length() > V8_FLAGS.max_inlined_bytecode_size.to_value() {
            return SharedFunctionInfoInlineability::ExceedsBytecodeLimit;
        }
        {
            rt::object!(mutex_guard = MutexGuardIfOffThread::construct(isolate.shared_function_info_access(), isolate));
            if self.has_break_info(isolate.get_main_thread_isolate_unsafe()) {
                return SharedFunctionInfoInlineability::MayContainBreakPoints;
            }
        }
        if self.optimization_disabled(code_kind) {
            return SharedFunctionInfoInlineability::HasOptimizationDisabled;
        }
        SharedFunctionInfoInlineability::IsInlineable
    }

    /// True if the outer class scope contains a private brand for
    /// private instance methods.
    #[inline]
    pub unsafe fn class_scope_has_private_brand(&self) -> bool {
        self.flags2().get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(&self, value: bool) {
        self.set_flags2(
            self.flags2()
                .with::<bool, 0, 1, 0, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(&self) -> bool {
        self.flags2().get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(&self, value: bool) {
        self.set_flags2(
            self.flags2()
                .with::<bool, 1, 1, 0, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_sparkplug_compiling(&self) -> bool {
        self.flags2().get::<bool, 2, 1, 0, 0, { BitField::<bool, 2, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_is_sparkplug_compiling(&self, value: bool) {
        self.set_flags2(
            self.flags2()
                .with::<bool, 2, 1, 0, 0, { BIT_FIELD_SHIFT_2 }, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn maglev_compilation_failed(&self) -> bool {
        self.flags2().get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_maglev_compilation_failed(&self, value: bool) {
        self.set_flags2(
            self.flags2()
                .with::<bool, 3, 1, 0, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn function_context_independent_compiled(&self) -> bool {
        self.flags2().get::<bool, 7, 1, 0, 0, { BitField::<bool, 7, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_function_context_independent_compiled(&self, value: bool) {
        self.set_flags2(
            self.flags2()
                .with::<bool, 7, 1, 0, 0, { BIT_FIELD_SHIFT_7 }, { BitField::<bool, 7, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// How the function appears in source text.
    #[inline]
    pub unsafe fn set_syntax_kind(&self, value: FunctionSyntaxKind) {
        self.set_relaxed_flags(self.relaxed_flags().with::<FunctionSyntaxKind, 7, 3, { <BitField<FunctionSyntaxKind, 7, 3>>::MASK_FUNCTION_SYNTAX_KIND }, 0, 0, 0, 0>(value));
    }

    #[inline]
    pub unsafe fn syntax_kind(&self) -> FunctionSyntaxKind {
        self.relaxed_flags().get::<FunctionSyntaxKind, 7, 3, 0, 0, 0>()
    }

    /// Indicates if this function can be lazy compiled.
    #[inline]
    pub unsafe fn allows_lazy_compilation(&self) -> bool {
        self.relaxed_flags().get::<bool, 12, 1, { <BitField<bool, 12, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_allows_lazy_compilation(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 12, 1, { <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }, 0, 0>(value),
        );
    }

    /// True if the function has any duplicated parameter names.
    #[inline]
    pub unsafe fn has_duplicate_parameters(&self) -> bool {
        self.relaxed_flags().get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_duplicate_parameters(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }, 0, 0>(value),
        );
    }

    /// Indicates whether the function is a native function.
    /// These needs special treatment in .call and .apply since
    /// null passed as the receiver should not be translated to the
    /// global object.
    #[inline]
    pub unsafe fn native(&self) -> bool {
        self.relaxed_flags().get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_native(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value),
        );
    }

    /// This class constructor needs to call out to an instance fields
    /// initializer. This flag is set when creating the
    /// SharedFunctionInfo as a reminder to emit the initializer call
    /// when generating code later.
    #[inline]
    pub unsafe fn requires_instance_members_initializer(&self) -> bool {
        self.relaxed_flags().get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }, 0, 0>(value),
        );
    }

    /// Indicates that the function was created by the Function function.
    /// Though it's anonymous, toString should treat it as if it had the name
    /// "anonymous".  We don't set the name itself so that the system does not
    /// see a binding for it.
    #[inline]
    pub unsafe fn name_should_print_as_anonymous(&self) -> bool {
        self.relaxed_flags().get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_name_should_print_as_anonymous(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }, 0, 0>(value),
        );
    }

    /// Indicates that the function has been reported for binary code coverage.
    #[inline]
    pub unsafe fn has_reported_binary_coverage(&self) -> bool {
        self.relaxed_flags().get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_reported_binary_coverage(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_25 }, 0, 0>(value),
        );
    }

    /// Is this function a top-level function (scripts, evals).
    #[inline]
    pub unsafe fn is_toplevel(&self) -> bool {
        self.relaxed_flags().get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_toplevel(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }, 0, 0>(value),
        );
    }

    /// [properties_are_final]: This bit is used to track if we have finished
    /// parsing its properties. The properties final bit is only used by
    /// class constructors to handle lazily parsed properties.
    #[inline]
    pub unsafe fn properties_are_final(&self) -> bool {
        self.relaxed_flags().get::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_properties_are_final(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_27 }, 0, 0>(value),
        );
    }

    /// Indicates that the private name lookups inside the function skips the
    /// closest outer class scope.
    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(&self) -> bool {
        self.relaxed_flags().get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_28 }, 0, 0>(value),
        );
    }

    /// Indicates that the function is a hoisted-in-context declaration.
    #[inline]
    pub unsafe fn is_hoisted_in_context(&self) -> bool {
        self.relaxed_flags().get::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_29 }, 0, 0>(value),
        );
    }

    /// Indicates that a class initializer's enclosing scope allowed await.
    #[inline]
    pub unsafe fn class_initializer_allows_await(&self) -> bool {
        self.relaxed_flags().get::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(&self, value: bool) {
        self.set_relaxed_flags(
            self.relaxed_flags()
                .with::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_30 }, 0, 0>(value),
        );
    }

    /// Indicates whether optimizations have been disabled for this shared function
    /// info. If we cannot optimize the function we disable optimization to avoid
    /// spending time attempting to optimize it again.
    #[inline]
    pub unsafe fn optimization_disabled(&self, kind: CodeKind) -> bool {
        match kind {
            CodeKind::MAGLEV => is_terminal_bailout_reason_for_maglev(self.disabled_optimization_reason()),
            CodeKind::TURBOFAN_JS => is_terminal_bailout_reason_for_turbofan(self.disabled_optimization_reason()),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn all_optimization_disabled(&self) -> bool {
        is_terminal_bailout_reason(self.disabled_optimization_reason())
    }

    /// The reason why optimization was disabled.
    #[inline]
    pub unsafe fn disabled_optimization_reason(&self) -> BailoutReason {
        self.flags(RELAXED_LOAD).disabled_optimization_reason()
    }

    /// Indicates the language mode.
    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        construct_language_mode(self.flags(RELAXED_LOAD).is_strict())
    }

    #[inline]
    pub unsafe fn set_language_mode(&self, language_mode: LanguageMode) {
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        // We only allow language mode transitions that set the same language mode
        // again or go up in the chain:
        rt::dcheck!(is_sloppy(self.language_mode()) || is_strict(language_mode));
        self.set_flags(self.flags(RELAXED_LOAD).with_is_strict(is_strict(language_mode)), RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn kind(&self) -> FunctionKind { self.flags(RELAXED_LOAD).function_kind() }

    #[inline]
    pub unsafe fn set_kind(&self, kind: FunctionKind) {
        self.set_flags(
            self.flags(RELAXED_LOAD).with_function_kind(kind).with_is_class_constructor(is_class_constructor(kind)),
            RELAXED_STORE,
        );
        self.update_function_map_index();
    }

    /// Indicates whether the source is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(&self) -> bool { matches!(self.syntax_kind(), FunctionSyntaxKind::Wrapped) }

    #[inline]
    pub unsafe fn construct_as_builtin(&self) -> bool { self.flags(RELAXED_LOAD).construct_as_builtin() }

    /// Determines and sets the ConstructAsBuiltinBit in |flags|, based on the
    /// |function_data|. Must be called when creating the SFI after other fields
    /// are initialized. The ConstructAsBuiltinBit determines whether
    /// JSBuiltinsConstructStub or JSConstructStubGeneric should be called to
    /// construct this function.
    #[inline]
    pub unsafe fn calculate_construct_as_builtin(&self) {
        let mut uses_builtins_construct_stub = false;
        if self.has_builtin_id() {
            let id = self.builtin_id();
            if id != builtin::CompileLazy && id != builtin::WasmMethodWrapper && id != builtin::EmptyFunction {
                uses_builtins_construct_stub = true;
            }
        } else if self.is_api_function() {
            uses_builtins_construct_stub = true;
        }
        self.set_flags(self.flags(RELAXED_LOAD).with_construct_as_builtin(uses_builtins_construct_stub), RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn age(&self) -> u16 { self.age.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn set_age(&self, value: u16) { self.age.store(value, MEMORY_ORDER_RELAXED); }

    /// Replaces the current age with a new value if the current value matches the
    /// one expected. Returns the value before this operation.
    #[inline]
    pub unsafe fn compare_exchange_age(&self, mut expected_age: u16, new_age: u16) -> u16 {
        self.age.compare_exchange_strong(expected_age.p(), new_age, MEMORY_ORDER_RELAXED);
        expected_age
    }

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn function_map_index(&self) -> i32 {
        // Note: Must be kept in sync with the FastNewClosure builtin.
        let index =
            Context::FIRST_FUNCTION_MAP_INDEX.wrapping_add(self.flags(RELAXED_LOAD).function_map_index() as i32);
        // DCHECK_LE(index, Context::LAST_FUNCTION_MAP_INDEX);
        index
    }

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn set_function_map_index(&self, mut index: i32) {
        rt::dcheck!(Context::FIRST_FUNCTION_MAP_INDEX <= index);
        // DCHECK_LE(index, Context::LAST_FUNCTION_MAP_INDEX);
        index = index.wrapping_sub(Context::FIRST_FUNCTION_MAP_INDEX);
        self.set_flags(self.flags(RELAXED_LOAD).with_function_map_index(index as u32), RELAXED_STORE);
    }

    /// Recalculates the |map_index| value after modifications of this shared info.
    #[inline]
    pub unsafe fn update_function_map_index(&self) {
        let map_index = Context::function_map_index(self.kind(), self.has_shared_name());
        self.set_function_map_index(map_index);
    }

    /// Set the formal parameter count so the function code will be
    /// called without using argument adaptor frames.
    #[inline]
    pub unsafe fn dont_adapt_arguments(&self) {
        // TODO(leszeks): Revise this DCHECK now that the code field is gone.
        rt::dcheck!(!self.has_wasm_exported_function_data(get_current_isolate_for_sandbox()));
        if self.has_builtin_id() {
            let builtin = self.builtin_id();
            if Builtins::KindOf(builtin) == Builtins::TFJ {
                let formal_parameter_count = Builtins::GetStackParameterCount(builtin);
                // If we have `kDontAdaptArgumentsSentinel` or no arguments, then we are
                // good. Otherwise this is a mismatch.
                if formal_parameter_count != kDontAdaptArgumentsSentinel as i32
                    && formal_parameter_count != js_parameter_count(0)
                {
                    v8_fatal(
                        c"Conflicting argument adaptation configuration (SFI vs call descriptor) for builtin: %s (%d)"
                            .p(),
                        rt::va!(Builtins::name(builtin), builtin),
                    );
                }
            }
        }
        self.set_formal_parameter_count(kDontAdaptArgumentsSentinel);
    }

    #[inline]
    pub unsafe fn has_scope_info(&self) -> bool { self.has_scope_info_with_tag(ACQUIRE_LOAD) }

    #[inline]
    pub unsafe fn has_scope_info_with_tag(&self, tag: AcquireLoadTag) -> bool {
        is_scope_info(self.name_or_scope_info(tag).base)
    }

    #[inline]
    pub unsafe fn scope_info_with_tag(&self, tag: AcquireLoadTag) -> Tagged<ScopeInfo> {
        let maybe_scope_info = self.name_or_scope_info(tag).base;
        if is_scope_info(maybe_scope_info) {
            return cast::<ScopeInfo, Object, _, _>(maybe_scope_info);
        }
        Tagged::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    /// Deprecated, use the ACQUIRE version instead.
    #[inline]
    pub unsafe fn scope_info(&self) -> Tagged<ScopeInfo> { self.scope_info_with_tag(ACQUIRE_LOAD) }

    #[inline]
    pub unsafe fn set_scope_info(&self, scope_info: Tagged<ScopeInfo>, mode: WriteBarrierMode) {
        // Move the existing name onto the ScopeInfo.
        let name_or_scope_info = self.name_or_scope_info(ACQUIRE_LOAD);
        let name: TaggedUnion<Union<Smi, String>, TaggedObject> = if is_scope_info(name_or_scope_info.base) {
            cast::<ScopeInfo, Union3<Smi, String, ScopeInfo>, _, Tagged<ScopeInfo>>(name_or_scope_info).function_name()
        } else {
            cast::<Union<Smi, String>, Union3<Smi, String, ScopeInfo>, _, TaggedUnion<Union<Smi, String>, TaggedObject>>(
                name_or_scope_info,
            )
        };
        // DCHECK(IsString(name) || name == NO_SHARED_NAME_SENTINEL);
        // ScopeInfo can get promoted to read-only space. Now that we reuse them after
        // flushing bytecode, we'll actually reinstall read-only scopeinfos on
        // SharedFunctionInfos if they required a context. The read-only scopeinfos
        // should already be fully initialized though, and hence will already have the
        // right function_name (and InferredName if relevant).
        if scope_info.function_name().ne(name.base.base) {
            scope_info.set_function_name(name);
        }
        if self.has_inferred_name()
            && self.inferred_name().length() != 0
            && scope_info.inferred_function_name_2().ne(self.inferred_name().base.base)
        {
            scope_info.set_inferred_function_name(self.inferred_name());
        }
        self.set_name_or_scope_info(TaggedUnionString::from_tagged(scope_info), RELEASE_STORE, mode);
    }

    /// Set scope_info without moving the existing name onto the ScopeInfo.
    #[inline]
    pub unsafe fn set_raw_scope_info(&self, scope_info: Tagged<ScopeInfo>, mode: WriteBarrierMode) {
        self.name_or_scope_info.store_heap_object_ptr_2(
            self.p().cast(),
            TaggedUnionString::from_tagged(scope_info),
            mode,
        );
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    // DCHECK(!is_compiled());
    // DCHECK(!has_feedback_metadata());
    pub unsafe fn outer_scope_info(&self) -> TaggedUnion<Union<ScopeInfo, TheHole>> {
        cast::<Union<ScopeInfo, TheHole>, Union3<ScopeInfo, FeedbackMetadata, TheHole>, _, _>(
            self.raw_outer_scope_info_or_feedback_metadata(),
        )
    }

    /// Get the outer scope info whether this function is compiled or not.
    #[inline]
    pub unsafe fn has_outer_scope_info(&self) -> bool {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            info.p(),
        ) {
            // DCHECK_IMPLIES(info->has_outer_scope_info(), !info->outer_scope_info()->is_empty());
            return info.has_outer_scope_info();
        }
        if self.is_compiled() {
            return false;
        }
        let maybe_outer_info = self.outer_scope_info();
        if is_the_hole_tagged(maybe_outer_info.base) {
            return false;
        }
        // DCHECK(!Cast<ScopeInfo>(maybe_outer_info)->is_empty());
        true
    }

    #[inline]
    pub unsafe fn get_outer_scope_info(&self) -> Tagged<ScopeInfo> {
        rt::dcheck!(self.has_outer_scope_info());
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            info.p(),
        ) {
            return info.outer_scope_info_2();
        }
        cast::<ScopeInfo, Union<ScopeInfo, TheHole>, _, _>(self.outer_scope_info())
    }

    #[inline]
    pub unsafe fn try_get_scope_info_for_merge(&self) -> Tagged<ScopeInfo> {
        let maybe_scope_info = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            return cast::<ScopeInfo, Object, _, _>(maybe_scope_info);
        }
        let maybe_outer_scope_info_or_feedback = TaggedObject::from_tagged_impl(
            self.raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(ACQUIRE_LOAD).base.base,
        );
        if is_scope_info(maybe_outer_scope_info_or_feedback) {
            return cast::<ScopeInfo, Object, _, _>(maybe_outer_scope_info_or_feedback);
        }
        Tagged::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    #[inline]
    pub unsafe fn try_get_outer_scope_info(&self) -> Tagged<ScopeInfo> {
        let mut scope_info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            scope_info.p(),
        ) {
            if scope_info.has_outer_scope_info() {
                return scope_info.outer_scope_info_2();
            }
            return Tagged::from_tagged_read_only(get_read_only_roots().empty_scope_info());
        }
        synchronization_point!(string_view::of(c"BeforeGetOuterScopeInfo"));
        let mut outer_scope_info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.raw_outer_scope_info_or_feedback_metadata_with_acquire_load_tag(ACQUIRE_LOAD),
            outer_scope_info.p(),
        ) {
            return outer_scope_info;
        }
        Tagged::from_tagged_read_only(get_read_only_roots().empty_scope_info())
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    pub unsafe fn set_outer_scope_info(&self, value: TaggedUnion<Union<ScopeInfo, TheHole>>, mode: WriteBarrierMode) {
        rt::dcheck!(!self.is_compiled());
        rt::dcheck!(is_the_hole_tagged(self.raw_outer_scope_info_or_feedback_metadata().base));
        rt::dcheck!(is_the_hole_tagged(value.base) || is_scope_info_heap_object(value.base));
        rt::dcheck!(!self.has_scope_info());
        self.set_raw_outer_scope_info_or_feedback_metadata(TaggedUnion::from_tagged_union(value), mode);
    }

    /// [feedback metadata] Metadata template for feedback vectors of instances of
    /// this function.
    #[inline]
    pub unsafe fn has_feedback_metadata(&self) -> bool {
        let raw = self.raw_outer_scope_info_or_feedback_metadata();
        is_feedback_metadata(raw.base)
    }

    #[inline]
    // DCHECK(has_feedback_metadata());
    pub unsafe fn feedback_metadata(&self) -> Tagged<FeedbackMetadata> {
        cast::<FeedbackMetadata, Union3<ScopeInfo, FeedbackMetadata, TheHole>, _, _>(
            self.raw_outer_scope_info_or_feedback_metadata(),
        )
    }

    #[inline]
    pub unsafe fn feedback_metadata_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<FeedbackMetadata> {
        let value = cast::<FeedbackMetadata, Union3<ScopeInfo, FeedbackMetadata, TheHole>, _, Tagged<FeedbackMetadata>>(
            self.outer_scope_info_or_feedback_metadata
                .acquire_load::<TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>(),
        );
        // DCHECK(has_feedback_metadata(ACQUIRE_LOAD));
        value
    }

    #[inline]
    pub unsafe fn set_feedback_metadata(
        &self,
        value: Tagged<FeedbackMetadata>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(!has_feedback_metadata(ACQUIRE_LOAD) && is_feedback_metadata(value));
        self.outer_scope_info_or_feedback_metadata.release_store(
            self.p().cast(),
            <TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::from_tagged(value),
            mode,
        );
    }

    /// Returns if this function has been compiled yet. Note: with bytecode
    /// flushing, any GC after this call is made could cause the function
    /// to become uncompiled. If you need to ensure the function remains compiled
    /// for some period of time, use IsCompiledScope instead.
    #[inline]
    pub unsafe fn is_compiled(&self) -> bool {
        self.get_untrusted_data().ne(Smi::from_enum_builtin(builtin::CompileLazy).base)
            && !self.has_uncompiled_data(get_current_isolate_for_sandbox())
    }

    /// Returns an IsCompiledScope which reports whether the function is compiled,
    /// and if compiled, will avoid the function becoming uncompiled while it is
    /// held.
    #[inline]
    pub unsafe fn is_compiled_scope_isolate(&self, isolate: Ptr<Isolate>) -> IsCompiledScope {
        IsCompiledScope::with_shared(Tagged::from_ptr(self.p()), isolate)
    }

    #[inline]
    pub unsafe fn is_compiled_scope_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> IsCompiledScope {
        rt::local!(v = IsCompiledScope::construct(Tagged::from_ptr(self.p()), isolate));
        *v
    }
}

impl IsCompiledScope {
    #[inline]
    pub unsafe fn with_shared(shared: Tagged<SharedFunctionInfo>, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { retain_code: MaybeHandle::new(), is_compiled: false };
        let data_obj = shared.get_trusted_data(IsolateForSandbox::from_isolate(isolate));
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data_obj, code.p()) {
            // DCHECK_EQ(code->kind(), CodeKind::BASELINE);
            data_obj.assign::<Union<BytecodeArray, InterpreterData>, _>(code.bytecode_or_interpreter_data());
        }
        // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
        // there is DebugInfo, then it will hold both the debug and original
        // BytecodeArray strongly, so it doesn't matter which of those we hold.
        let mut bytecode = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(data_obj, bytecode.p()) {
            this.retain_code =
                MaybeHandle::<HeapObject>::from_handle(handle::<_, Handle_2<BytecodeArray>>(bytecode, isolate));
            this.is_compiled = true;
        } else {
            let mut interpreter_data = <Tagged<InterpreterData>>::new();
            if try_cast_tagged_union::<InterpreterData, _, _, _, CastTraitsInterpreterData, _>(
                data_obj,
                interpreter_data.p(),
            ) {
                this.retain_code = MaybeHandle::<HeapObject>::from_handle(handle::<_, Handle_2<BytecodeArray>>(
                    interpreter_data.bytecode_array(),
                    isolate,
                ));
                this.is_compiled = true;
            } else if is_uncompiled_data(data_obj.base) {
                this.retain_code = MaybeHandle::<HeapObject>::new();
                this.is_compiled = false;
            } else {
                this.retain_code = MaybeHandle::<HeapObject>::new();
                this.is_compiled = shared.is_compiled();
            }
        }
        rt::dcheck!(!!this.retain_code.base.is_null() || this.is_compiled());
        // DCHECK_EQ(shared->is_compiled(), is_compiled());
        this
    }

    #[inline]
    pub unsafe fn construct(&self, shared: Tagged<SharedFunctionInfo>, isolate: Ptr<LocalIsolate>) {
        self.m().retain_code = MaybeHandle::<HeapObject>::new();
        self.m().is_compiled = false;
        let data_obj = shared.get_trusted_data(IsolateForSandbox::from_local_isolate(isolate));
        let default = move || {
            self.m().retain_code = MaybeHandle::<HeapObject>::new();
            self.m().is_compiled = shared.is_compiled();
        };
        let mut data = <Tagged<TrustedObject>>::new();
        if try_cast_tagged_union::<TrustedObject, _, _, _, CastTraitsTrustedObject, _>(data_obj, data.p()) {
            let mut code = <Tagged<Code>>::new();
            if try_cast_tagged::<Code, _, _, _, CastTraitsCode, _>(data, code.p()) {
                // DCHECK(code->kind() == CodeKind::BASELINE);
                data_obj.assign::<Union<BytecodeArray, InterpreterData>, _>(code.bytecode_or_interpreter_data());
            }
            // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
            // there is DebugInfo, then it will hold both the debug and original
            // BytecodeArray strongly, so it doesn't matter which of those we hold.
            let mut bytecode = <Tagged<BytecodeArray>>::new();
            if try_cast_tagged::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(data, bytecode.p()) {
                self.m().retain_code = MaybeHandle::<HeapObject>::from_handle(
                    isolate.heap_mut().new_persistent_handle::<BytecodeArray, _, Handle_2<BytecodeArray>>(bytecode),
                );
                self.m().is_compiled = true;
            } else {
                let mut interpreter_data = <Tagged<InterpreterData>>::new();
                if try_cast_tagged::<InterpreterData, _, _, _, CastTraitsInterpreterData, _>(data, interpreter_data.p())
                {
                    self.m().retain_code = MaybeHandle::<HeapObject>::from_handle(
                        isolate.heap_mut().new_persistent_handle::<BytecodeArray, _, Handle_2<BytecodeArray>>(
                            interpreter_data.bytecode_array(),
                        ),
                    );
                    self.m().is_compiled = true;
                } else if is_2::<UncompiledData, _, _, CastTraitsUncompiledData, _>(data) {
                    self.m().retain_code = MaybeHandle::<HeapObject>::new();
                    self.m().is_compiled = false;
                } else {
                    default();
                }
            }
        } else {
            default();
        }
        rt::dcheck!(!!self.retain_code.base.is_null() || self.is_compiled());
        // DCHECK_EQ(shared->is_compiled(), is_compiled());
    }
}

impl IsBaselineCompiledScope {
    #[inline]
    pub unsafe fn new(shared: Tagged<SharedFunctionInfo>, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { retain_code: MaybeHandle::new(), is_compiled: false };
        let data_obj = shared.get_trusted_data(IsolateForSandbox::from_isolate(isolate));
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data_obj, code.p()) {
            // DCHECK_EQ(code->kind(), CodeKind::BASELINE);
            this.retain_code = MaybeHandle::<Code>::from_handle(handle::<_, Handle_2<Code>>(code, isolate));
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
    pub unsafe fn has_simple_parameters(&self) -> bool {
        self.scope_info_with_tag(ACQUIRE_LOAD).has_simple_parameters()
    }

    #[inline]
    pub unsafe fn can_collect_source_position(&self, isolate: Ptr<Isolate>) -> bool {
        // This function is called during heap iteration and so might see
        // dead-but-inconsistent SFIs, e.g. those referencing an unpublished trusted
        // object, so we need to check for that here.
        V8_FLAGS.enable_lazy_source_positions.to_value()
            && !self.has_unpublished_trusted_data(IsolateForSandbox::from_isolate(isolate))
            && self.has_bytecode_array()
            && !self.get_bytecode_array_isolate(isolate).has_source_position_table()
    }

    #[inline]
    pub unsafe fn is_api_function(&self) -> bool { is_function_template_info(self.get_untrusted_data()) }

    #[inline]
    // DCHECK(is_api_function());
    pub unsafe fn api_func_data(&self) -> Tagged<FunctionTemplateInfo> {
        cast::<FunctionTemplateInfo, Object, _, _>(self.get_untrusted_data())
    }

    #[inline]
    pub unsafe fn has_bytecode_array(&self) -> bool {
        let data = self.get_trusted_data(get_current_isolate_for_sandbox());
        // If the SFI has no trusted data, get_trusted_data() will return Smi::zero().
        if HeapObject::is_smi(data) {
            return false;
        }
        is_bytecode_array(data.base) || is_interpreter_data(data.base) || is_code(data.base)
    }

    #[inline]
    pub unsafe fn get_bytecode_array_isolate(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        let main_isolate = isolate.get_main_thread_isolate_unsafe();
        self.get_bytecode_array_internal(main_isolate)
    }

    #[inline]
    pub unsafe fn get_bytecode_array_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Tagged<BytecodeArray> {
        rt::object!(mutex_guard = MutexGuardIfOffThread::construct(isolate.shared_function_info_access(), isolate));
        let main_isolate = isolate.get_main_thread_isolate_unsafe();
        self.get_bytecode_array_internal(main_isolate)
    }
}

rt::forward!(SharedFunctionInfo as GetBytecodeArray<Isolate>: get_bytecode_array(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> = Self::get_bytecode_array_isolate);
rt::forward!(SharedFunctionInfo as GetBytecodeArray<LocalIsolate>: get_bytecode_array(&self, isolate: Ptr<LocalIsolate>) -> Tagged<BytecodeArray> = Self::get_bytecode_array_local_isolate);

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn get_bytecode_array_for_gc(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        // Can only be used during GC when all threads are halted.
        rt::dcheck!(matches!(Isolate::Current().heap_mut().gc_state(), HeapState::MARK_COMPACT));
        self.get_bytecode_array_internal(isolate)
    }

    #[inline]
    pub unsafe fn get_bytecode_arrays(&self, isolate: Ptr<Isolate>) -> BytecodeArrays {
        rt::dcheck!(self.has_bytecode_array());
        let debug_info = self.try_get_debug_info(isolate);
        if debug_info.base.base.base.base.base.has_value() && debug_info.value_mut().has_instrumented_bytecode_array() {
            rt::local!(v, BytecodeArrays);
            *v.original().m() = debug_info.value_mut().original_bytecode_array_isolate(isolate);
            *v.active().m() = debug_info.value_mut().debug_bytecode_array_with_isolate(isolate);
            return *v;
        }
        let active = self.get_active_bytecode_array(isolate);
        rt::local!(v, BytecodeArrays);
        *v.original().m() = active;
        *v.active().m() = active;
        *v
    }

    #[inline]
    pub unsafe fn get_bytecode_array_internal(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        self.get_bytecode_arrays(isolate).original().read_unaligned()
    }

    #[inline]
    pub unsafe fn get_active_bytecode_array(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        let data = self.get_trusted_data(IsolateForSandbox::from_isolate(isolate));
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data, baseline_code.p()) {
            data.assign::<Union<BytecodeArray, InterpreterData>, _>(baseline_code.bytecode_or_interpreter_data());
        }
        let mut bytecode_array = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(data, bytecode_array.p()) {
            return bytecode_array;
        }
        sbx_cast_union::<InterpreterData, _, _, _, CastTraitsInterpreterData>(data).bytecode_array()
    }

    #[inline]
    pub unsafe fn set_active_bytecode_array(&self, bytecode: Tagged<BytecodeArray>, isolate: IsolateForSandbox) {
        // We don't allow setting the active bytecode array on baseline-optimized
        // functions. They should have been flushed earlier.
        rt::dcheck!(!self.has_baseline_code());
        if self.has_interpreter_data(isolate) {
            self.interpreter_data(isolate).set_bytecode_array(bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            rt::dcheck!(self.has_bytecode_array());
            self.overwrite_bytecode_array(bytecode);
        }
    }

    /// Sets the bytecode for this SFI. This is only allowed when this SFI has not
    /// yet been compiled or if it has been "uncompiled", or in other words when
    /// there is no existing bytecode yet.
    #[inline]
    pub unsafe fn set_bytecode_array(&self, bytecode: Tagged<BytecodeArray>) {
        // DCHECK(get_untrusted_data() == Smi::from_enum(Builtin::CompileLazy) ||
        //     has_uncompiled_data(get_current_isolate_for_sandbox()));
        self.set_trusted_data(Tagged::from_tagged(bytecode), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Like set_bytecode_array but allows overwriting existing bytecode.
    #[inline]
    pub unsafe fn overwrite_bytecode_array(&self, bytecode: Tagged<BytecodeArray>) {
        rt::dcheck!(self.has_bytecode_array());
        self.set_trusted_data(Tagged::from_tagged(bytecode), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    // DCHECK(has_interpreter_data(isolate));
    pub unsafe fn interpreter_trampoline(&self, isolate: IsolateForSandbox) -> Tagged<Code> {
        self.interpreter_data(isolate).interpreter_trampoline()
    }

    #[inline]
    pub unsafe fn has_interpreter_data(&self, isolate: IsolateForSandbox) -> bool {
        let data = self.get_trusted_data(isolate);
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data, baseline_code.p()) {
            // DCHECK_EQ(baseline_code->kind(), CodeKind::BASELINE);
            data.assign::<Union<BytecodeArray, InterpreterData>, _>(baseline_code.bytecode_or_interpreter_data());
        }
        is_interpreter_data(data.base)
    }

    #[inline]
    pub unsafe fn interpreter_data(&self, isolate: IsolateForSandbox) -> Tagged<InterpreterData> {
        rt::dcheck!(self.has_interpreter_data(isolate));
        let data = self.get_trusted_data(isolate);
        let mut baseline_code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data, baseline_code.p()) {
            // DCHECK_EQ(baseline_code->kind(), CodeKind::BASELINE);
            data.assign::<Union<BytecodeArray, InterpreterData>, _>(baseline_code.bytecode_or_interpreter_data());
        }
        sbx_cast_union::<_, _, _, _, CastTraitsInterpreterData>(data)
    }

    #[inline]
    pub unsafe fn set_interpreter_data(
        &self,
        isolate: Ptr<Isolate>,
        interpreter_data: Tagged<InterpreterData>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(isolate.interpreted_frames_native_stack());
        rt::dcheck!(!self.has_baseline_code());
        self.set_trusted_data(Tagged::from_tagged(interpreter_data), mode);
    }

    #[inline]
    pub unsafe fn has_baseline_code(&self) -> bool {
        let data = self.get_trusted_data(get_current_isolate_for_sandbox());
        let mut code = <Tagged<Code>>::new();
        if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(data, code.p()) {
            // DCHECK_EQ(code->kind(), CodeKind::BASELINE);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn baseline_code(&self, tag: AcquireLoadTag) -> Tagged<Code> {
        rt::dcheck!(self.has_baseline_code());
        let isolate = get_current_isolate_for_sandbox();
        let code = self.get_trusted_data_as::<Code>(isolate);
        sbxcheck_eq!(code.kind(), c"code->kind() == CodeKind::BASELINE");
        code
    }

    #[inline]
    pub unsafe fn set_baseline_code(&self, baseline_code: Tagged<Code>, tag: ReleaseStoreTag, mode: WriteBarrierMode) {
        // DCHECK_EQ(baseline_code->kind(), CodeKind::BASELINE);
        self.set_trusted_data(Tagged::from_tagged(baseline_code), mode);
    }

    #[inline]
    pub unsafe fn flush_baseline_code(&self) {
        rt::dcheck!(self.has_baseline_code());
        let new_data =
            <Tagged<TrustedObject>>::from_tagged_union(self.baseline_code(ACQUIRE_LOAD).bytecode_or_interpreter_data());
        rt::dcheck!(is_bytecode_array_heap_object(new_data.base) || is_interpreter_data_heap_object(new_data.base));
        self.set_trusted_data(
            trusted_cast::<ExposedTrustedObject, TrustedObject, _, _>(new_data),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_wasm_function_data(&self, isolate: IsolateForSandbox) -> bool {
        is_wasm_function_data(self.get_trusted_data(isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_exported_function_data(&self, isolate: IsolateForSandbox) -> bool {
        is_wasm_exported_function_data(self.get_trusted_data(isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_capi_function_data(&self, isolate: IsolateForSandbox) -> bool {
        is_wasm_capi_function_data(self.get_trusted_data(isolate).base)
    }

    #[inline]
    pub unsafe fn has_wasm_resume_data(&self) -> bool { is_wasm_resume_data(self.get_untrusted_data()) }

    /// Note: The accessors below will read a trusted pointer; when accessing it
    /// again, you must assume that it might have been swapped out e.g. by a
    /// concurrently running worker.
    #[inline]
    pub unsafe fn wasm_function_data(&self) -> Tagged<WasmFunctionData> {
        // TODO(saelo): It would be nicer if the caller provided an
        // IsolateForSandbox.
        let isolate = get_current_isolate_for_sandbox();
        rt::dcheck!(self.has_wasm_function_data(isolate));
        self.get_trusted_data_as::<WasmFunctionData>(isolate)
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data(&self) -> Tagged<WasmExportedFunctionData> {
        let isolate = get_current_isolate_for_sandbox();
        rt::dcheck!(self.has_wasm_exported_function_data(isolate));
        self.get_trusted_data_as::<WasmExportedFunctionData>(isolate)
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data(&self) -> Tagged<WasmCapiFunctionData> {
        let isolate = get_current_isolate_for_sandbox();
        rt::dcheck!(self.has_wasm_capi_function_data(isolate));
        self.get_trusted_data_as::<WasmCapiFunctionData>(isolate)
    }

    #[inline]
    // DCHECK(has_wasm_resume_data());
    pub unsafe fn wasm_resume_data(&self) -> Tagged<WasmResumeData> {
        cast::<WasmResumeData, Object, _, _>(self.get_untrusted_data())
    }

    /// builtin corresponds to the auto-generated Builtin enum.
    #[inline]
    pub unsafe fn has_builtin_id(&self) -> bool {
        let data = self.get_untrusted_data();
        HeapObject::is_smi_object(data) && Builtins::IsBuiltinId_2(Smi::to_int(data))
    }

    #[inline]
    pub unsafe fn builtin_id(&self) -> Builtin {
        rt::dcheck!(self.has_builtin_id());
        let id = Smi::to_int(self.get_untrusted_data());
        // The builtin id is read from the heap and so must be assumed to be
        // untrusted in the sandbox attacker model. As it is considered trusted by
        // e.g. `get_code` (when fetching the code for this SFI), we validate it here.
        sbxcheck!(Builtins::IsBuiltinId_2(id), c"Builtins::IsBuiltinId(id)");
        Builtins::FromInt(id)
    }

    #[inline]
    pub unsafe fn set_builtin_id(&self, builtin: Builtin) {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        self.set_untrusted_data(
            TaggedObject::from_tagged_impl(Smi::from_int(builtin).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_uncompiled_data(&self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data(self.get_trusted_data(isolate).base)
    }

    #[inline]
    // DCHECK(has_uncompiled_data(isolate));
    pub unsafe fn uncompiled_data(&self, isolate: IsolateForSandbox) -> Tagged<UncompiledData> {
        self.get_trusted_data_as::<UncompiledData>(isolate)
    }

    #[inline]
    pub unsafe fn set_uncompiled_data(&self, uncompiled_data: Tagged<UncompiledData>, mode: WriteBarrierMode) {
        rt::dcheck!(is_uncompiled_data_heap_object(uncompiled_data.base));
        self.set_trusted_data(Tagged::from_tagged(uncompiled_data), mode);
    }

    #[inline]
    pub unsafe fn has_uncompiled_data_with_preparse_data(&self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data_with_preparse_data(self.get_trusted_data(isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data(
        &self,
        isolate: IsolateForSandbox,
    ) -> Tagged<UncompiledDataWithPreparseData> {
        rt::dcheck!(self.has_uncompiled_data_with_preparse_data(isolate));
        let data = self.uncompiled_data(isolate);
        // TODO(saelo): this SBXCHECK is needed because our type tags don't currently
        // support type hierarchies.
        sbx_cast::<_, _, CastTraitsUncompiledDataWithPreparseData>(data)
    }

    #[inline]
    pub unsafe fn has_uncompiled_data_without_preparse_data(&self, isolate: IsolateForSandbox) -> bool {
        is_uncompiled_data_without_preparse_data(self.get_trusted_data(isolate).base)
    }

    /// Clear out pre-parsed scope data from UncompiledDataWithPreparseData,
    /// turning it into UncompiledDataWithoutPreparseData.
    #[inline]
    pub unsafe fn clear_preparse_data(&self, isolate: IsolateForSandbox) {
        rt::dcheck!(self.has_uncompiled_data_with_preparse_data(isolate));
        let data = self.uncompiled_data_with_preparse_data(isolate);
        // Trim off the pre-parsed scope data from the uncompiled data by swapping the
        // map, leaving only an uncompiled data without pre-parsed scope.
        let no_gc = DisallowGarbageCollection::new();
        let heap = Isolate::Current().heap_mut();
        // We are basically trimming that object to its supertype, so recorded slots
        // within the object don't need to be invalidated.
        heap.notify_object_layout_change(
            data.base,
            no_gc.p(),
            InvalidateRecordedSlots::new(false),
            InvalidateExternalPointerSlots::new(false),
            0,
        );
        const { assert!(size_of::<UncompiledDataWithoutPreparseData>() < size_of::<UncompiledDataWithPreparseData>()) };
        const { assert!(size_of::<UncompiledDataWithoutPreparseData>() == size_of::<UncompiledData>()) };
        // Fill the remaining space with filler and clear slots in the trimmed area.
        let old_size = data.size();
        rt::dcheck!(size_of::<UncompiledDataWithPreparseData>() as i128 <= old_size as i128);
        heap.notify_object_size_change(
            data.base,
            old_size,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            ClearRecordedSlots::new(true),
        );
        // Swap the map.
        data.set_map_isolate::<Isolate>(
            heap.isolate(),
            Tagged::from_tagged_read_only(get_read_only_roots().uncompiled_data_without_preparse_data_map()),
            RELEASE_STORE,
        );
        // Ensure that the clear was successful.
        rt::dcheck!(self.has_uncompiled_data_without_preparse_data(isolate));
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn init_after_bytecode_flush(
        &self,
        isolate: Ptr<Isolate>,
        inferred_name: Tagged<String>,
        start_position: i32,
        end_position: i32,
        gc_notify_updated_slot: Ptr<
            function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
        >,
    ) {
        self.set_inferred_name(inferred_name, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        gc_notify_updated_slot.call_2(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            CompressedObjectSlot::from_tagged_impl(self.inferred_name.p().cast()),
            inferred_name.base,
        );
        self.set_start_position(start_position);
        self.set_end_position(end_position);
        self.init_and_publish(isolate);
    }
}

impl SharedFunctionInfo {
    /// The inferred_name is inferred from variable or property assignment of this
    /// function. It is used to facilitate debugging and profiling of JavaScript
    /// code written in OO style, where almost all functions are anonymous but are
    /// assigned to object properties.
    #[inline]
    pub unsafe fn has_inferred_name(&self) -> bool {
        let scope_info = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(scope_info) {
            return cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(scope_info).has_inferred_function_name();
        }
        self.has_uncompiled_data(get_current_isolate_for_sandbox())
    }

    #[inline]
    pub unsafe fn inferred_name(&self) -> Tagged<String> {
        let maybe_scope_info = self.name_or_scope_info(ACQUIRE_LOAD).base;
        if is_scope_info(maybe_scope_info) {
            let scope_info = cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(maybe_scope_info);
            if scope_info.has_inferred_function_name() {
                let name = scope_info.inferred_function_name_2();
                if is_string(name) {
                    return cast::<String, Object, _, _>(name);
                }
            }
        } else {
            let isolate = get_current_isolate_for_sandbox();
            if self.has_uncompiled_data(isolate) {
                return self.uncompiled_data(isolate).inferred_name();
            }
        }
        Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string())
    }

    /// Whether this function is defined in user-provided JavaScript code.
    #[inline]
    pub unsafe fn is_user_java_script(&self) -> bool {
        let script_obj = TaggedObject::from_tagged_impl(self.script().base);
        if is_undefined_object(script_obj) {
            return false;
        }
        let script = cast::<Script, Object, _, Tagged<Script>>(script_obj);
        script.is_user_java_script()
    }

    /// Tells whether this function should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    #[inline]
    pub unsafe fn is_subject_to_debugging(&self) -> bool {
        if self.has_wasm_exported_function_data(get_current_isolate_for_sandbox()) {
            return false;
        }
        self.is_user_java_script()
    }

    #[inline]
    pub unsafe fn can_discard_compiled(&self, out_data: Ptr<TaggedUnionInterpreterData>) -> bool {
        let data = self.get_trusted_data(get_current_isolate_for_sandbox());
        // If the SFI has no trusted data, get_trusted_data() will return Smi::zero().
        if HeapObject::is_smi(data) {
            return false;
        }
        let mut discardable_data = TaggedUnionInterpreterData::new();
        if !try_cast::<
            Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>,
            Union<Smi, TrustedObject>,
            _,
            _,
            CastTraitsImplUnionBytecodeArray,
            (),
            (),
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(data, discardable_data.p())
        {
            return false;
        }
        // DCHECK_IMPLIES(IsCode(discardable_data), trusted_cast<Code>(discardable_data)->kind() == CodeKind::BASELINE);
        if !out_data.is_null() {
            *out_data.m() = discardable_data;
        }
        true
    }

    #[inline]
    pub unsafe fn is_class_constructor(&self) -> bool { self.flags(RELAXED_LOAD).is_class_constructor() }

    /// Whether or not the number of expected properties may change.
    #[inline]
    pub unsafe fn set_are_properties_final(&self, value: bool) {
        if self.is_class_constructor() {
            self.set_properties_are_final(value);
        }
    }

    /// Whether or not the number of expected properties may change.
    #[inline]
    pub unsafe fn are_properties_final(&self) -> bool {
        let bit = self.properties_are_final();
        bit && self.is_class_constructor()
    }
}

impl SharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn shared_info(&self) -> Tagged<SharedFunctionInfo> { self.shared_info.load() }

    #[inline]
    pub unsafe fn set_shared_info(&self, value: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        self.shared_info.store(self.base.base.p(), value, mode);
    }
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn block_ids(&self) -> Tagged<ByteArray> { self.block_ids.load() }

    #[inline]
    pub unsafe fn set_block_ids(&self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        self.block_ids.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn counts(&self) -> Tagged<ByteArray> { self.counts.load() }

    #[inline]
    pub unsafe fn set_counts(&self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        self.counts.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn branches(&self) -> Tagged<ByteArray> { self.branches.load() }

    #[inline]
    pub unsafe fn set_branches(&self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        self.branches.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn name(&self) -> Tagged<String> { self.name.load() }

    #[inline]
    pub unsafe fn set_name(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.name.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn schedule(&self) -> Tagged<String> { self.schedule.load() }

    #[inline]
    pub unsafe fn set_schedule(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.schedule.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn code(&self) -> Tagged<String> { self.code.load() }

    #[inline]
    pub unsafe fn set_code(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.code.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn hash(&self) -> TaggedSmi { self.hash.load_smi() }

    #[inline]
    pub unsafe fn set_hash(&self, value: TaggedSmi) {
        self.hash.store_smi(self.p().cast(), value, WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

impl SharedFunctionInfo {
    pub unsafe fn get_trusted_data(
        &self,
        isolate: IsolateForSandbox,
    ) -> TaggedUnion<Union<Smi, TrustedObject>, TaggedObject> {
        trusted_cast::<Union<Smi, TrustedObject>, Object, _, _>(self.trusted_function_data.load_if_published(isolate))
    }

    pub unsafe fn hash(&self) -> u32 {
        // Hash SharedFunctionInfo based on its start position and script id. Note: we
        // don't use the function's literal id since getting that is slow for compiled
        // functions.
        let start_pos = self.start_position();
        let script_id: i32 = if is_script_heap_object(self.script()) {
            cast::<Script, HeapObject, _, Tagged<Script>>(self.script()).id()
        } else {
            0
        };
        hash_combine(start_pos, script_id.p()) as u32
    }

    /// Initializes the SharedFunctionInfo after allocation. Leaves the
    /// SharedFunctionInfo in a state where it is safe for the GC to visit it.
    ///
    /// Important: These constructors MUST not allocate.
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, unique_id: i32) {
        HeapObject::construct(self, witness.roots().shared_function_info_map());
        self.m().trusted_function_data = TrustedPointerMember::<ExposedTrustedObject>::new();
        self.untrusted_function_data.construct_from_object(Smi::from_enum_builtin(builtin::Illegal));
        self.name_or_scope_info.construct::<TaggedObject>(Self::NO_SHARED_NAME_SENTINEL);
        self.outer_scope_info_or_feedback_metadata
            .construct_from_read_only::<_, TaggedUnion<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>(
                witness.roots().the_hole_value(),
            );
        self.script.construct_from_read_only_undefined(witness.roots().undefined_value());
        self.m().length = 0;
        self.m().formal_parameter_count = js_parameter_count(0) as u16;
        self.m().function_token_offset = 0;
        self.m().expected_nof_properties = 0;
        self.m().flags2 = SharedFunctionInfoFlags2::new();
        self.m().flags =
            AtomicSharedFunctionInfoFlags::from_value(SharedFunctionInfoFlags::new().with_construct_as_builtin(true));
        self.m().function_literal_id = atomic::<i32, __atomic_base<i32>>::from_value(INVALID_INFO_ID);
        self.m().unique_id = unique_id;
        self.m().age = atomic::<u16, __atomic_base<u16>>::from_value(0);
        self.m().feedback_slot = atomic::<u16, __atomic_base<u16>>::from_value(0);
        self.update_function_map_index();
    }

    pub unsafe fn construct_with_other(
        &self,
        witness: Ptr<AllocationWitness>,
        other: Tagged<Self>,
        isolate: IsolateForSandbox,
    ) {
        HeapObject::construct(self, witness.roots().shared_function_info_map());
        self.m().trusted_function_data = TrustedPointerMember::<ExposedTrustedObject>::new();
        self.untrusted_function_data.construct_from_object(Smi::from_enum_builtin(builtin::Illegal));
        self.name_or_scope_info.construct::<TaggedObject>(Self::NO_SHARED_NAME_SENTINEL);
        self.m().outer_scope_info_or_feedback_metadata =
            <TaggedMember<Union3<ScopeInfo, FeedbackMetadata, TheHole>>>::new();
        self.m().script = <TaggedMember<HeapObject>>::new();
        self.m().length = 0;
        self.m().formal_parameter_count = js_parameter_count(0) as u16;
        self.m().function_token_offset = 0;
        self.m().expected_nof_properties = 0;
        self.m().flags2 = SharedFunctionInfoFlags2::new();
        self.m().flags =
            AtomicSharedFunctionInfoFlags::from_value(SharedFunctionInfoFlags::new().with_construct_as_builtin(true));
        self.m().function_literal_id = atomic::<i32, __atomic_base<i32>>::from_value(INVALID_INFO_ID);
        self.m().age = atomic::<u16, __atomic_base<u16>>::from_value(0);
        self.m().feedback_slot = atomic::<u16, __atomic_base<u16>>::from_value(0);
        self.copy_from(other, isolate);
    }

    /// LINT.IfChange(get_shared_function_info_code)
    pub unsafe fn get_code(&self, isolate: Ptr<Isolate>) -> Tagged<Code> {
        if self.has_trusted_data() {
            let trusted_data = self.get_trusted_data(IsolateForSandbox::from_isolate(isolate));
            // DCHECK(trusted_data != Smi::zero());
            if is_bytecode_array(trusted_data.base) {
                // Having a bytecode array means we are a compiled, interpreted function.
                rt::dcheck!(self.has_bytecode_array());
                return isolate.builtins().code(builtin::InterpreterEntryTrampoline);
            }
            let mut code = <Tagged<Code>>::new();
            if try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(trusted_data, code.p()) {
                // Having baseline Code means we are a compiled, baseline function.
                rt::dcheck!(self.has_baseline_code());
                sbxcheck_eq!(code.kind(), c"code->kind() == CodeKind::BASELINE");
                return code;
            }
            if is_interpreter_data(trusted_data.base) {
                let mut code = self.interpreter_trampoline(IsolateForSandbox::from_isolate(isolate));
                rt::dcheck!(is_code_heap_object(code.base));
                // DCHECK(code->is_interpreter_trampoline_builtin());
                return code;
            }
            if is_uncompiled_data(trusted_data.base) {
                // Having uncompiled data (with or without scope) means we need to
                // compile.
                rt::dcheck!(self.has_uncompiled_data(IsolateForSandbox::from_isolate(isolate)));
                return isolate.builtins().code(builtin::CompileLazy);
            }
            // Wasm functions (WasmExportedFunction and WasmCapiFunction) install their
            // wrapper code directly into the JSDispatchTable at creation time (and on
            // tier-up), rather than storing it on the SharedFunctionInfo.
            check!(!is_wasm_function_data(trusted_data.base), c"!IsWasmFunctionData(trusted_data)");
        } else {
            // DCHECK(HasUntrustedData());
            let untrusted_data = self.get_untrusted_data();
            if HeapObject::is_smi_object(untrusted_data) {
                // Holding a Smi means we are a builtin.
                rt::dcheck!(self.has_builtin_id());
                return isolate.builtins().code(self.builtin_id());
            }
            if is_function_template_info(untrusted_data) {
                // Having a function template info means we are an API function.
                rt::dcheck!(self.is_api_function());
                return isolate.builtins().code(builtin::HandleApiCallOrConstruct);
            }
            if is_wasm_resume_data(untrusted_data) {
                if matches!(
                    OnResume::from_raw(
                        cast::<WasmResumeData, Object, _, Tagged<WasmResumeData>>(untrusted_data).on_resume()
                    ),
                    OnResume::Continue
                ) {
                    return isolate.builtins().code(builtin::WasmResume);
                } else {
                    return isolate.builtins().code(builtin::WasmReject);
                }
            }
        }
        unreachable!()
    }
}

impl SharedFunctionInfoScriptIterator {
    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:get_shared_function_info_code)

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, script: Tagged<Script>) {
        self.construct(handle(script.infos(), isolate));
    }

    pub unsafe fn construct(&self, infos: Handle_2<WeakFixedArray>) {
        self.m().infos = infos;
        self.m().index = 0;
    }

    pub unsafe fn next(&self) -> Tagged<SharedFunctionInfo> {
        let infos_len = *Ptr::to(&mut self.infos.ulength()).value_move();
        while self.index < infos_len {
            let raw = self.infos.get({
                let v = self.index;
                self.m().index = v.wrapping_add(1);
                v
            });
            let mut heap_object = TaggedHeapObject::new();
            if !raw.get_heap_object_with_result_weak(heap_object.p())
                || !is_shared_function_info_heap_object(heap_object)
            {
                continue;
            }
            return cast::<SharedFunctionInfo, HeapObject, _, _>(heap_object);
        }
        Tagged::new()
    }

    /// Reset the iterator to run on |script|.
    pub unsafe fn reset(&self, isolate: Ptr<Isolate>, script: Tagged<Script>) {
        self.m().infos = handle::<_, Handle_2<WeakFixedArray>>(script.infos(), isolate);
        self.m().index = 0;
    }
}

impl SharedFunctionInfo {
    pub unsafe fn set_script_isolate_for_sandbox(
        &self,
        isolate: IsolateForSandbox,
        roots: ReadOnlyRoots,
        script_object: TaggedHeapObject,
        function_literal_id: i32,
        reset_preparsed_scope_data: bool,
    ) {
        if self.script().base.eq(script_object.base) {
            return;
        }
        if reset_preparsed_scope_data && self.has_uncompiled_data_with_preparse_data(isolate) {
            self.clear_preparse_data(isolate);
        }
        // Add shared function info to new script's list. If a collection occurs,
        // the shared function info may be temporarily in two lists.
        // This is okay because the gc-time processing of these lists can tolerate
        // duplicates.
        if is_script_heap_object(script_object) {
            rt::dcheck!(!is_script_heap_object(self.script()));
            let script = cast::<Script, HeapObject, _, Tagged<Script>>(script_object);
            let list = script.infos();
            // Release-store: this SFI was just allocated and initialised; the infos()
            // array is read concurrently by
            // BackgroundMergeTask::begin_merge_in_background.
            list.set_value_release_store_tag(
                function_literal_id as u32,
                TaggedUnion::from_tagged_weak(make_weak(Tagged::from_ptr(self.p()))),
                RELEASE_STORE,
                DEFAULT_MODE,
            );
        } else {
            rt::dcheck!(is_script_heap_object(self.script()));
            // Remove shared function info from old script's list.
            let old_script = cast::<Script, HeapObject, _, Tagged<Script>>(self.script());
            let list = old_script.infos();
            list.set_value(
                function_literal_id as u32,
                TaggedUnion::from_tagged_read_only(roots.undefined_value()),
                DEFAULT_MODE,
            );
        }
        // Finally set new script.
        self.set_script(script_object, RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Copy the data from another SharedFunctionInfo. Used for copying data into
    /// and out of a placeholder SharedFunctionInfo, for off-thread compilation
    /// which is not allowed to touch a main-thread-visible SharedFunctionInfo.
    pub unsafe fn copy_from(&self, other: Tagged<Self>, isolate: IsolateForSandbox) {
        self.set_name_or_scope_info(
            other.name_or_scope_info(ACQUIRE_LOAD),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_outer_scope_info_or_feedback_metadata(
            other.outer_scope_info_or_feedback_metadata(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_script(
            other.script_with_acquire_load_tag(ACQUIRE_LOAD),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_length(other.length());
        self.set_formal_parameter_count(other.formal_parameter_count());
        self.set_function_token_offset(other.function_token_offset());
        self.set_expected_nof_properties(other.expected_nof_properties());
        self.set_flags2(other.flags2());
        self.set_flags(other.flags(RELAXED_LOAD), RELAXED_STORE);
        self.set_function_literal_id(other.function_literal_id(RELAXED_LOAD), RELAXED_STORE);
        self.set_unique_id(other.unique_id());
        self.set_age(0);
        // Install code last to ensure that the entire SFI is properly initialized if
        // it's compiled.
        if other.has_trusted_data() {
            self.set_trusted_data(
                trusted_cast::<ExposedTrustedObject, Union<Smi, TrustedObject>, _, _>(other.get_trusted_data(isolate)),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            self.set_untrusted_data(other.get_untrusted_data(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        self.set_feedback_slot(other.feedback_slot());
    }

    /// All DebugInfo accessors forward to the Debug object which stores DebugInfo
    /// objects in a sidetable.
    pub unsafe fn has_debug_info(&self, isolate: Ptr<Isolate>) -> bool {
        isolate.debug().has_debug_info(Tagged::from_ptr(self.p()))
    }

    /// Needs to be kept in sync with Scope::unique_id_in_script and
    /// ScopeInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(&self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if self.function_literal_id(RELAXED_LOAD) == FUNCTION_LITERAL_ID_TOP_LEVEL {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if matches!(self.syntax_kind(), FunctionSyntaxKind::Wrapped) {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        self.start_position().wrapping_add(is_default_constructor(self.kind()) as i32)
    }

    pub unsafe fn get_debug_info(&self, isolate: Ptr<Isolate>) -> Tagged<DebugInfo> {
        *Ptr::to(&mut isolate.debug().try_get_debug_info(Tagged::from_ptr(self.p()))).value_move()
    }

    pub unsafe fn try_get_debug_info(&self, isolate: Ptr<Isolate>) -> optional_3<Tagged<DebugInfo>> {
        isolate.debug().try_get_debug_info(Tagged::from_ptr(self.p()))
    }

    pub unsafe fn has_break_info(&self, isolate: Ptr<Isolate>) -> bool {
        isolate.debug().has_break_info(Tagged::from_ptr(self.p()))
    }

    pub unsafe fn break_at_entry(&self, isolate: Ptr<Isolate>) -> bool {
        isolate.debug().break_at_entry(Tagged::from_ptr(self.p()))
    }

    pub unsafe fn has_coverage_info(&self, isolate: Ptr<Isolate>) -> bool {
        isolate.debug().has_coverage_info(Tagged::from_ptr(self.p()))
    }

    // DCHECK(has_coverage_info(isolate));
    pub unsafe fn get_coverage_info(&self, isolate: Ptr<Isolate>) -> Tagged<CoverageInfo> {
        cast::<CoverageInfo, Union<CoverageInfo, Undefined>, _, _>(self.get_debug_info(isolate).coverage_info())
    }

    /// The function's name if it is non-empty, otherwise the inferred name.
    pub unsafe fn debug_name_c_str(&self) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        if self.has_wasm_exported_function_data(get_current_isolate_for_sandbox()) {
            return WasmExportedFunction::get_debug_name(self.wasm_exported_function_data().internal().sig());
        }
        let mut function_name = self.name();
        if function_name.length() == 0 {
            function_name = self.inferred_name();
        }
        function_name.to_c_string(Ptr::null())
    }

    pub unsafe fn debug_name(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<Self>,
        allow_allocation: AllowAllocation,
    ) -> Handle_2<String> {
        if shared.has_wasm_exported_function_data(IsolateForSandbox::from_isolate(isolate))
            && *allow_allocation.to_ref()
        {
            return isolate
                .factory()
                .new_string_from_utf8(
                    string_view::from_value(rt::scoped(shared.debug_name_c_str()).0.get()),
                    AllocationType::Young,
                )
                .to_handle_checked();
        }
        let function_kind = shared.kind();
        if is_class_initializer_function(function_kind) {
            return Handle_2::from_handle::<InternalizedString>(
                if is_class_instance_initializer_function(function_kind) {
                    isolate.factory().instance_members_initializer_string()
                } else {
                    isolate.factory().static_initializer_string()
                },
            );
        }
        let mut function_name = shared.name();
        if function_name.length() == 0 {
            function_name = shared.inferred_name();
        }
        handle(function_name, isolate)
    }

    /// Used for flags such as --turbo-filter.
    pub unsafe fn passes_filter(&self, raw_filter: Ptr<i8>) -> bool {
        // Filters are almost always "*", so check for that and exit quickly.
        if *raw_filter.add(0) as u8 == b'*' && *raw_filter.add(1) == 0 {
            return true;
        }
        passes_filter(
            string_view::from_value(rt::scoped(self.debug_name_c_str()).0.get()),
            string_view::from_value(raw_filter),
        )
    }

    /// [source code]: Source code for the function.
    pub unsafe fn has_source_code(&self) -> bool {
        !is_undefined(self.script())
            && !is_undefined(cast::<Script, HeapObject, _, Tagged<Script>>(self.script()).source().base)
            && cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(self.script()).source(),
            )
            .length()
                > 0
    }

    /// Discard the compiled metadata. If called during GC then
    /// |gc_notify_updated_slot| should be used to record any slot updates.
    pub unsafe fn discard_compiled_metadata(
        &self,
        isolate: Ptr<Isolate>,
        gc_notify_updated_slot: Ptr<
            function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
        >,
    ) {
        if self.has_feedback_metadata() {
            if V8_FLAGS.trace_flush_code.to_value() {
                rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
                printf_io_file(scope.file(), c"[discarding compiled metadata for ".p(), rt::va!());
                short_print(TaggedObject::from_heap_object(self.p().cast()), scope.file());
                printf_io_file(scope.file(), c"]\n".p(), rt::va!());
            }
            if self.scope_info().has_outer_scope_info() {
                let outer_scope_info = self.scope_info().outer_scope_info_2();
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                self.set_raw_outer_scope_info_or_feedback_metadata(
                    TaggedUnion::from_tagged(outer_scope_info),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                gc_notify_updated_slot.call_2(
                    TaggedHeapObject::from_heap_object(self.p().cast()),
                    self.raw_field(offset_of!(Self, outer_scope_info_or_feedback_metadata) as i32),
                    outer_scope_info.base,
                );
            } else {
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                self.set_raw_outer_scope_info_or_feedback_metadata(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            // DCHECK(is_the_hole(outer_scope_info()) || is_scope_info(outer_scope_info()));
        }
        // TODO(rmcilroy): Possibly discard ScopeInfo here as well.
    }

    pub unsafe fn discard_compiled(isolate: Ptr<Isolate>, shared_info: DirectHandle<Self>) {
        // DCHECK(shared_info->can_discard_compiled());
        let inferred_name_val = Handle_2::with_object(shared_info.inferred_name(), isolate);
        let start_position = shared_info.start_position();
        let end_position = shared_info.end_position();
        let mut data = MaybeDirectHandle::<UncompiledData>::new();
        if !shared_info.has_uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate)) {
            // Create a new UncompiledData, without pre-parsed scope.
            data = MaybeDirectHandle::<UncompiledData>::from_direct_handle_uncompiled_data_without_preparse_data(
                isolate.factory().new_uncompiled_data_without_preparse_data::<Isolate>(
                    DirectHandle::from_handle(inferred_name_val),
                    start_position,
                    end_position,
                ),
            );
        }
        // If the GC runs after changing one but not both fields below, it could see
        // the SharedFunctionInfo in an unexpected state.
        {
            rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
            shared_info.discard_compiled_metadata(isolate, {
                t.p().construct(SharedFunctionInfoClosure { _empty: 0 });
                t.live()
            });
        }
        // Replace compiled data with a new UncompiledData object.
        if shared_info.has_uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate)) {
            // If this is uncompiled data with a pre-parsed scope data, we can just
            // clear out the scope data and keep the uncompiled data.
            shared_info.clear_preparse_data(IsolateForSandbox::from_isolate(isolate));
        // DCHECK(data.is_null());
        } else {
            // Update the function data to point to the UncompiledData without preparse
            // data created above. Use the raw function data setter to avoid validity
            // checks, since we're performing the unusual task of decompiling.
            shared_info.set_trusted_data(
                Tagged::from_tagged(data.to_handle_checked().deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn get_source_code(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        if !shared.has_source_code() {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        let source = Handle_2::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).source(),
            ),
            isolate,
        );
        DirectHandle::from_handle_string(isolate.factory().new_sub_string_handle(
            source,
            shared.start_position() as u32,
            shared.end_position() as u32,
        ))
    }

    pub unsafe fn get_source_code_harmony(isolate: Ptr<Isolate>, shared: DirectHandle<Self>) -> Handle<Object> {
        if !shared.has_source_code() {
            return Handle::from_handle(isolate.factory().undefined_value());
        }
        let script_source = Handle_2::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).source(),
            ),
            isolate,
        );
        let start_pos = shared.function_token_position();
        rt::dcheck!(start_pos != NO_SOURCE_POSITION);
        let source =
            isolate.factory().new_sub_string_handle(script_source, start_pos as u32, shared.end_position() as u32);
        if !shared.is_wrapped() {
            return Handle::from_handle(source);
        }
        // DCHECK(!shared->name_should_print_as_anonymous());
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_c_string_literal::<10, 10>(Ptr::new(rt::literal(b"function \0")));
        builder.append_string_string(<DirectHandle<String>>::with_object(shared.name(), isolate));
        builder.append_character(b'(');
        let args = <DirectHandle<FixedArray>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).wrapped_arguments(),
            isolate,
        );
        let argc = *Ptr::to(&mut args.ulength()).value_move();
        for i in 0..argc {
            if i > 0 {
                builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b", \0")));
            }
            builder.append_string_string(<DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(args.get(i)),
                isolate,
            ));
        }
        builder.append_c_string_literal::<5, 5>(Ptr::new(rt::literal(b") {\n\0")));
        builder.append_string_string(DirectHandle::from_handle(source));
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b"\n}\0")));
        let mut result = <DirectHandle<String>>::new();
        if builder.finish(ShouldThrow::DontThrow).to_handle(result.p()) {
            return Handle::from_handle(indirect_handle_with_isolate(result, isolate));
        }
        // This should be extremely rare (only when {source} is close to
        // String::MAX_LENGTH), but it is reachable.
        Handle::from_handle(
            isolate.factory().new_string_from_ascii_checked(c"<too long to print>".p(), AllocationType::Young),
        )
    }

    /// Source size of this function.
    pub unsafe fn source_size(&self) -> i32 { self.end_position().wrapping_sub(self.start_position()) }
}

/// Output the source code without any allocation in the heap.
pub unsafe fn print_source_code_of(os: Ptr<ostream>, v: Ptr<SourceCodeOf>) -> Ptr<ostream> {
    let s = v.value;
    // For some native functions there is no source.
    if !s.has_source_code() {
        return print_str(os, c"<No Source>".p());
    }
    // Get the source for the script which this function came from.
    // Don't use Cast<String> because we don't want more assertion errors while
    // we are already creating a stack dump.
    let script_source =
        unchecked_cast_union_3::<_, Tagged<String>>(cast::<Script, HeapObject, _, Tagged<Script>>(s.script()).source());
    if !s.is_toplevel() {
        print_str(os, c"function ".p());
        let name = s.name();
        if name.length() > 0 {
            name.print_uc16(os, 0, -1);
        }
    }
    let len = s.end_position().wrapping_sub(s.start_position());
    if len <= v.max_length || v.max_length < 0 {
        script_source.print_uc16(os, s.start_position(), s.end_position());
        os
    } else {
        script_source.print_uc16(os, s.start_position(), s.start_position().wrapping_add(v.max_length));
        print_str(os, c"...\n".p())
    }
}

impl SharedFunctionInfo {
    /// Disable (further) attempted optimization of all functions sharing this
    /// shared function info.
    pub unsafe fn disable_optimization(&self, isolate: Ptr<Isolate>, reason: BailoutReason) {
        rt::dcheck!(!matches!(reason, BailoutReason::NoReason));
        self.set_flags(self.flags(RELAXED_LOAD).with_disabled_optimization_reason(reason), RELAXED_STORE);
        // Code should be the lazy compilation stub or else interpreted.
        isolate.logger().code_disable_opt_event(
            direct_handle_tagged::<AbstractCode, _, Handle_2<AbstractCode>>(self.abstract_code(isolate), isolate),
            direct_handle_tagged::<Self, _, Handle_2<Self>>(Tagged::from_ptr(self.p()), isolate),
        );
        if V8_FLAGS.trace_opt.to_value() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
            printf_io_file(scope.file(), c"[disabled optimization for ".p(), rt::va!());
            short_print(TaggedObject::from_heap_object(self.p().cast()), scope.file());
            printf_io_file(scope.file(), c", reason: %s]\n".p(), rt::va!(get_bailout_reason(reason)));
        }
    }
}

pub trait CreateAndSetUncompiledData<IsolateT>: Sized {
    unsafe fn create_and_set_uncompiled_data(isolate: Ptr<IsolateT>, lit: Ptr<FunctionLiteral>);
}

impl SharedFunctionInfo {
    pub unsafe fn create_and_set_uncompiled_data_isolate(isolate: Ptr<Isolate>, lit: Ptr<FunctionLiteral>) {
        // DCHECK(!lit->shared_function_info()->has_uncompiled_data(isolate));
        let scope_data = lit.produced_preparse_data();
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data = scope_data.serialize(isolate);
            if lit.should_parallel_compile() {
                <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data_and_job(
                    isolate.factory().new_uncompiled_data_with_preparse_data_and_job::<Isolate>(
                        DirectHandle::from_handle(lit.get_inferred_name_isolate(isolate)),
                        lit.start_position(),
                        lit.end_position(),
                        DirectHandle::from_handle(preparse_data),
                    ),
                )
            } else {
                <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data(
                    isolate.factory().new_uncompiled_data_with_preparse_data::<Isolate>(
                        DirectHandle::from_handle(lit.get_inferred_name_isolate(isolate)),
                        lit.start_position(),
                        lit.end_position(),
                        DirectHandle::from_handle(preparse_data),
                    ),
                )
            }
        } else if lit.should_parallel_compile() {
            <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_without_preparse_data_with_job(
                isolate.factory().new_uncompiled_data_without_preparse_data_with_job::<Isolate>(
                    DirectHandle::from_handle(lit.get_inferred_name_isolate(isolate)),
                    lit.start_position(),
                    lit.end_position(),
                ),
            )
        } else {
            <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_without_preparse_data(
                isolate.factory().new_uncompiled_data_without_preparse_data::<Isolate>(
                    DirectHandle::from_handle(lit.get_inferred_name_isolate(isolate)),
                    lit.start_position(),
                    lit.end_position(),
                ),
            )
        };
        lit.shared_function_info().set_uncompiled_data(data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn create_and_set_uncompiled_data_local_isolate(isolate: Ptr<LocalIsolate>, lit: Ptr<FunctionLiteral>) {
        // DCHECK(!lit->shared_function_info()->has_uncompiled_data(isolate));
        let scope_data = lit.produced_preparse_data();
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data = scope_data.serialize_local_isolate(isolate);
            if lit.should_parallel_compile() {
                <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data_and_job(
                    isolate.factory().new_uncompiled_data_with_preparse_data_and_job::<LocalIsolate>(
                        DirectHandle::from_handle(lit.get_inferred_name(isolate)),
                        lit.start_position(),
                        lit.end_position(),
                        DirectHandle::from_handle(preparse_data),
                    ),
                )
            } else {
                <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_with_preparse_data(
                    isolate.factory().new_uncompiled_data_with_preparse_data::<LocalIsolate>(
                        DirectHandle::from_handle(lit.get_inferred_name(isolate)),
                        lit.start_position(),
                        lit.end_position(),
                        DirectHandle::from_handle(preparse_data),
                    ),
                )
            }
        } else if lit.should_parallel_compile() {
            <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_without_preparse_data_with_job(
                isolate.factory().new_uncompiled_data_without_preparse_data_with_job::<LocalIsolate>(
                    DirectHandle::from_handle(lit.get_inferred_name(isolate)),
                    lit.start_position(),
                    lit.end_position(),
                ),
            )
        } else {
            <DirectHandle<UncompiledData>>::from_direct_handle_uncompiled_data_without_preparse_data(
                isolate.factory().new_uncompiled_data_without_preparse_data::<LocalIsolate>(
                    DirectHandle::from_handle(lit.get_inferred_name(isolate)),
                    lit.start_position(),
                    lit.end_position(),
                ),
            )
        };
        lit.shared_function_info().set_uncompiled_data(data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

rt::forward!(SharedFunctionInfo as CreateAndSetUncompiledData<Isolate>: create_and_set_uncompiled_data(isolate: Ptr<Isolate>, lit: Ptr<FunctionLiteral>) = Self::create_and_set_uncompiled_data_isolate);
rt::forward!(SharedFunctionInfo as CreateAndSetUncompiledData<LocalIsolate>: create_and_set_uncompiled_data(isolate: Ptr<LocalIsolate>, lit: Ptr<FunctionLiteral>) = Self::create_and_set_uncompiled_data_local_isolate);

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn get_property_estimate_from_literal(&self, literal: Ptr<FunctionLiteral>) -> u16 {
        let mut estimate = literal.expected_property_count();
        // If this is a class constructor, we may have already parsed fields.
        if self.is_class_constructor() {
            estimate = estimate.wrapping_add(self.expected_nof_properties() as i32);
        }
        estimate as u16
    }

    /// Updates the expected number of properties based on estimate from parser.
    pub unsafe fn update_expected_nof_properties_from_estimate(&self, literal: Ptr<FunctionLiteral>) {
        // Limit actual estimate to fit in a 8 bit field, we will never allocate
        // more than this in any case.
        const { assert!(JSObject::MAX_IN_OBJECT_PROPERTIES <= MAX_UINT8) };
        let estimate = self.get_property_estimate_from_literal(literal) as i32;
        self.set_expected_nof_properties(estimate.min(MAX_UINT8) as u8);
    }

    pub unsafe fn update_and_finalize_expected_nof_properties_from_estimate(&self, literal: Ptr<FunctionLiteral>) {
        rt::dcheck!(literal.should_eager_compile());
        if self.are_properties_final() {
            return;
        }
        let mut estimate = self.get_property_estimate_from_literal(literal) as i32;
        // If no properties are added in the constructor, they are more likely
        // to be added later.
        if estimate == 0 {
            estimate = 2;
        }
        // Limit actual estimate to fit in a 8 bit field, we will never allocate
        // more than this in any case.
        const { assert!(JSObject::MAX_IN_OBJECT_PROPERTIES <= MAX_UINT8) };
        estimate = estimate.min(MAX_UINT8);
        self.set_expected_nof_properties(estimate as u8);
        self.set_are_properties_final(true);
    }

    /// Sets the FunctionTokenOffset field based on the given token position and
    /// start position.
    pub unsafe fn set_function_token_position(&self, function_token_position: i32, start_position: i32) {
        let mut offset: i32 = if function_token_position == NO_SOURCE_POSITION {
            0
        } else {
            start_position.wrapping_sub(function_token_position)
        };
        if offset > Self::MAXIMUM_FUNCTION_TOKEN_OFFSET {
            offset = Self::FUNCTION_TOKEN_OUT_OF_RANGE as i32;
        }
        self.set_raw_function_token_offset(offset as u16);
    }

    pub unsafe fn start_position(&self) -> i32 {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            info.p(),
        ) {
            return info.start_position();
        }
        let isolate = get_current_isolate_for_sandbox();
        if self.has_uncompiled_data(isolate) {
            // Works with or without scope.
            return self.uncompiled_data(isolate).start_position();
        }
        if self.is_api_function() {
            return 0;
        }
        if self.has_builtin_id() {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID CompileLazy. Since the source positions are not
            // known at this point, we return NO_SOURCE_POSITION. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if self.builtin_id() == builtin::CompileLazy {
                return NO_SOURCE_POSITION;
            }
            return 0;
        }
        if self.has_wasm_exported_function_data(isolate) {
            let instance_data = self.wasm_exported_function_data().instance_data();
            let func_index = self.wasm_exported_function_data().function_index();
            let function = instance_data.module().functions.index(func_index as usize);
            return function.code.offset() as i32;
        }
        NO_SOURCE_POSITION
    }

    pub unsafe fn end_position(&self) -> i32 {
        let mut info = <Tagged<ScopeInfo>>::new();
        if try_cast_tagged_union::<ScopeInfo, _, _, _, CastTraitsScopeInfo, _>(
            self.name_or_scope_info(ACQUIRE_LOAD),
            info.p(),
        ) {
            return info.end_position();
        }
        let isolate = get_current_isolate_for_sandbox();
        if self.has_uncompiled_data(isolate) {
            // Works with or without scope.
            return self.uncompiled_data(isolate).end_position();
        }
        if self.is_api_function() {
            return 0;
        }
        if self.has_builtin_id() {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID CompileLazy. Since the source positions are not
            // known at this point, we return NO_SOURCE_POSITION. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if self.builtin_id() == builtin::CompileLazy {
                return NO_SOURCE_POSITION;
            }
            return 0;
        }
        if self.has_wasm_exported_function_data(isolate) {
            let instance_data = self.wasm_exported_function_data().instance_data();
            let func_index = self.wasm_exported_function_data().function_index();
            let function = instance_data.module().functions.index(func_index as usize);
            return function.code.end_offset() as i32;
        }
        NO_SOURCE_POSITION
    }

    pub unsafe fn cached_tiering_decision(&self) -> CachedTieringDecision { self.flags2().cached_tiering_decision() }

    pub unsafe fn set_cached_tiering_decision(&self, decision: CachedTieringDecision) {
        self.set_flags2(self.flags2().with_cached_tiering_decision(decision));
    }

    pub unsafe fn ensure_bytecode_array_available(
        isolate: Ptr<Isolate>,
        shared_info: Handle_2<Self>,
        is_compiled_scope: Ptr<IsCompiledScope>,
        flag: CreateSourcePositions,
    ) {
        if !shared_info.has_bytecode_array() {
            if !Compiler::compile_shared_function_info(
                isolate,
                shared_info,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope,
                flag,
            ) {
                fatal!(c"Failed to compile shared info that was already compiled before");
            }
        // DCHECK(shared_info->GetBytecodeArray(isolate)->has_source_position_table());
        } else {
            is_compiled_scope.assign_move(Ptr::to(&mut shared_info.is_compiled_scope_isolate(isolate)));
        }
    }

    pub unsafe fn ensure_source_positions_available(mut isolate: Ptr<Isolate>, shared_info: DirectHandle<Self>) {
        if shared_info.can_collect_source_position(isolate) {
            rt::scoped!(OptionalExceptionScope, exception_scope = OptionalExceptionScope::new());
            if isolate.has_exception() {
                exception_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
            }
            Compiler::collect_source_positions(isolate, shared_info);
        }
    }

    /// Sets the bytecode in {shared}'s DebugInfo as the bytecode to
    /// be returned by following calls to get_active_bytecode_array. Stores a
    /// reference to the original bytecode in the DebugInfo.
    pub unsafe fn install_debug_bytecode(shared: DirectHandle<Self>, isolate: Ptr<Isolate>) {
        // DCHECK(shared->has_bytecode_array());
        let original_bytecode_array =
            <DirectHandle<BytecodeArray>>::with_object(shared.get_bytecode_array_isolate(isolate), isolate);
        let debug_bytecode_array = isolate.factory().copy_bytecode_array(original_bytecode_array);
        let _guard = rt::scoped(MutexGuard::new(isolate.shared_function_info_access()));
        let debug_info = shared.get_debug_info(isolate);
        debug_info.set_original_bytecode_array(
            original_bytecode_array.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        debug_info.set_debug_bytecode_array(
            debug_bytecode_array.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        shared.set_active_bytecode_array(debug_bytecode_array.deref(), IsolateForSandbox::from_isolate(isolate));
    }

    /// Removes the debug bytecode and restores the original bytecode to be
    /// returned by following calls to get_active_bytecode_array.
    pub unsafe fn uninstall_debug_bytecode(shared: Tagged<Self>, isolate: Ptr<Isolate>) {
        let _guard = rt::scoped(MutexGuard::new(isolate.shared_function_info_access()));
        let debug_info = shared.get_debug_info(isolate);
        let original_bytecode_array = debug_info.original_bytecode_array_isolate(isolate);
        // DCHECK(!shared->has_baseline_code());
        shared.set_active_bytecode_array(original_bytecode_array, IsolateForSandbox::from_isolate(isolate));
        debug_info.clear_original_bytecode_array();
        debug_info.clear_debug_bytecode_array();
    }

    pub unsafe fn ensure_old_for_testing(sfi: Tagged<Self>) { sfi.set_age(Self::MAX_AGE); }
}

pub unsafe fn print_shared_function_info_inlineability(
    os: Ptr<ostream>,
    i: SharedFunctionInfoInlineability,
) -> Ptr<ostream> {
    match i {
        SharedFunctionInfoInlineability::HasNoScript => {
            print_str(os, c"has no script".p());
        }
        SharedFunctionInfoInlineability::NeedsBinaryCoverage => {
            print_str(os, c"needs binary coverage".p());
        }
        SharedFunctionInfoInlineability::IsBuiltin => {
            print_str(os, c"is builtin".p());
        }
        SharedFunctionInfoInlineability::IsNotUserCode => {
            print_str(os, c"is not user code".p());
        }
        SharedFunctionInfoInlineability::HasNoBytecode => {
            print_str(os, c"has no bytecode".p());
        }
        SharedFunctionInfoInlineability::ExceedsBytecodeLimit => {
            print_str(os, c"exceeds bytecode limit".p());
        }
        SharedFunctionInfoInlineability::MayContainBreakPoints => {
            print_str(os, c"may contain breakpoints".p());
        }
        SharedFunctionInfoInlineability::HasOptimizationDisabled => {
            print_str(os, c"has optimization disabled".p());
        }
        SharedFunctionInfoInlineability::IsInlineable => {
            print_str(os, c"is inlineable (!)".p());
        }
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<SharedFunctionInfoInlineability>: op_shl(os: Self, i: SharedFunctionInfoInlineability) -> Self = print_shared_function_info_inlineability);

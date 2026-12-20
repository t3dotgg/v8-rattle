// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/shared-function-info-inl.h, src/objects/shared-function-info.cc, src/objects/shared-function-info.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string_view::string_view;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{
    AllowAllocation, ClearRecordedSlots, CreateSourcePositions, InvalidateExternalPointerSlots,
    InvalidateRecordedSlots, SafeHeapObjectSize,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{
    BailoutReason, GetBailoutReason, IsTerminalBailoutReason, IsTerminalBailoutReasonForMaglev,
    IsTerminalBailoutReasonForTurbofan,
};
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, CachedTieringDecision, JSParameterCount, LanguageMode, RelaxedLoadTag, RelaxedStoreTag,
    ReleaseStoreTag, allocation_type, construct_language_mode, is_sloppy, is_strict, kAcquireLoad, kByteSize,
    kDontAdaptArgumentsSentinel, kDontThrow, kFunctionLiteralIdTopLevel, kInvalidInfoId, kJSArgcReceiverSlots,
    kMaxUInt16, kMaxUInt8, kNoSourcePosition, kRelaxedLoad, kRelaxedStore, kReleaseStore, kTaggedSize,
};
use crate::src::copies::base::hashing::hash_combine_i32_i32;
use crate::src::copies::base::logging::CmpEQImpl_CodeKind_CodeKind;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::{
    __Cr___atomic_base_Flags_0_f7ff6, __Cr_atomic_Flags_fcb00, __atomic_base_u16_0, atomic_u16,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_667c0;
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_ExceptionScope, optional_Tagged_DebugInfo,
};
use crate::src::copies::lib::__vector::vector::vector_WasmFunction;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::isolate::{Isolate, MutexGuardIfOffThread_Isolate};
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_BytecodeArray, DirectHandle_FixedArray, DirectHandle_Object, DirectHandle_PreparseData,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_UncompiledData, Handle_Object,
    Handle_PreparseData, Handle_SharedFunctionInfo, Handle_String_, Handle_WeakFixedArray, direct_handle_AbstractCode,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, handle_BytecodeArray, handle_Code,
    handle_String_, handle_WeakFixedArray, indirect_handle_String__Isolate_ptr,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_UncompiledData, MaybeHandle_Code, MaybeHandle_HeapObject};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::code_events::Logger;
use crate::src::objects::bit_field_group::{BitFieldGroup_Flags2_u8, internal_BitFieldGroup_Flags_u32_22407};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_026d, Cast_0593, Cast_3567, Cast_43da, Cast_AbstractCode_Code_Tagged, Cast_AbstractCode_c297,
    Cast_Code_Code_Tagged, Cast_CoverageInfo_8021, Cast_FeedbackMetadata_ea0c, Cast_ScopeInfo_3ed2,
    Cast_ScopeInfo_Object_Tagged, Cast_ScopeInfo_bb7e, Cast_Script_HeapObject_Tagged, Cast_Script_Object_Tagged,
    Cast_String__Object_Tagged, Cast_String__Union_Smi_String__Tagged, Cast_String__c240, Cast_UncompiledData_85cf,
    Cast_WasmFunctionData_3b8a, Cast_WasmResumeData_Object_Tagged, Cast_d483, Cast_d596,
    Is_UncompiledData_TrustedObject, SbxCast_InterpreterData_ba02, SbxCast_f1e5, TrustedCast_8714, TrustedCast_9c58,
    TrustedCast_fa59, TryCast_BytecodeArray_732f, TryCast_BytecodeArray_b73f, TryCast_Code_TrustedObject_Tagged,
    TryCast_Code_ac7f, TryCast_InterpreterData_3adc, TryCast_InterpreterData_8c70, TryCast_ScopeInfo_1f02,
    TryCast_ScopeInfo_651f, TryCast_TrustedObject_f079, TryCast_f874, UncheckedCast_String__Union_String__Undefined,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{
    FunctionKind, IsClassConstructor, IsClassInitializerFunction, IsClassInstanceInitializerFunction,
    IsDefaultConstructor, function_kind,
};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsBytecodeArray, IsCode, IsFeedbackMetadata, IsFunctionTemplateInfo,
    IsInterpreterData, IsScopeInfo, IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject, IsString,
    IsUncompiledData, IsUncompiledDataWithPreparseData, IsUncompiledDataWithoutPreparseData, IsWasmCapiFunctionData,
    IsWasmExportedFunctionData, IsWasmFunctionData, IsWasmResumeData,
};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak_SharedFunctionInfo, Tagged_487e, Tagged_AbstractCode, Tagged_ByteArray, Tagged_BytecodeArray, Tagged_Code,
    Tagged_CoverageInfo, Tagged_DebugInfo, Tagged_ExposedTrustedObject, Tagged_FeedbackMetadata,
    Tagged_FunctionTemplateInfo, Tagged_HeapObject, Tagged_InterpreterData, Tagged_Map, Tagged_MaybeObject,
    Tagged_Object, Tagged_PreparseData, Tagged_ScopeInfo, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi,
    Tagged_String_, Tagged_TrustedObject, Tagged_UncompiledData, Tagged_UncompiledDataWithPreparseData,
    Tagged_Union_ScopeInfo_TheHole, Tagged_Union_Smi_String_, Tagged_Union_Smi_String__ScopeInfo,
    Tagged_Union_Smi_TrustedObject, Tagged_WasmCapiFunctionData, Tagged_WasmExportedFunctionData,
    Tagged_WasmFunctionData, Tagged_WasmResumeData, Tagged_a326,
};
use crate::src::objects::tagged_field::{
    TaggedMember_92bb, TaggedMember_ByteArray, TaggedMember_BytecodeArray_baf2, TaggedMember_Code_144a,
    TaggedMember_HeapObject, TaggedMember_Object, TaggedMember_PreparseData, TaggedMember_SharedFunctionInfo,
    TaggedMember_Smi, TaggedMember_String_, TaggedMember_Union_Smi_String__ScopeInfo,
};
use crate::src::objects::tagged_impl::{TaggedImpl_0_u32, TaggedImpl_1_usize};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::parsing::preparse_data::ProducedPreparseData_vtable;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::trusted_pointer::{TrustedPointerField, TrustedPointerMember_ExposedTrustedObject_8_13};
use crate::src::sandbox::trusted_pointer_tag::kSFITrustedDataTrustedPointerRange;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{PassesFilter, PrintF__IO_FILE_ptr};
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction, WasmResumeData,
    WasmTrustedInstanceData, on_resume,
};
use std::mem::offset_of;

impl PreparseData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, data_length: i32, children_length: i32) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).preparse_data_map());
        (*this).data_length_ = data_length;
        (*this).children_length_ = children_length;
        MemsetTagged_CompressedObjectSlot(
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(Self::children(this) as *const TaggedImpl_0_u32).base,
            Tagged_MaybeObject::new_ReadOnly_Null(AllocationWitness::roots(witness).null_value()),
            children_length as usize,
        );
        Self::clear_padding(this);
    }

    // static
    #[inline]
    pub unsafe fn SizeFor(data_length: i32, children_length: i32) -> i32 {
        Self::OffsetOfDataStart_PreparseData()
            .wrapping_add(Self::ChildrenOffsetInData(data_length))
            .wrapping_add(children_length.wrapping_mul(size_of::<TaggedMember_PreparseData>() as i32))
    }

    #[inline]
    pub unsafe fn children_start_offset(this: *const Self) -> i32 {
        Self::OffsetOfDataStart_PreparseData().wrapping_add(Self::ChildrenOffsetInData(Self::data_length(this)))
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        let data_end_offset: i32 = Self::data_length(this).wrapping_mul(size_of::<u8>() as i32);
        let padding_size: i32 = Self::ChildrenOffsetInData(Self::data_length(this)).wrapping_sub(data_end_offset);
        if padding_size == 0 {
            return;
        }
        rt::memset(
            (Self::data_and_children(this) as *mut i8).offset(data_end_offset as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8 { *Self::data_const(this).offset(index as isize) }

    #[inline]
    pub unsafe fn copy_in(this: *mut Self, index: i32, buffer: *const u8, length: i32) {
        rt::memcpy(
            Self::data(this).offset(index as isize) as *mut rt::c_void,
            buffer as *const rt::c_void,
            length as usize,
        );
    }

    #[inline]
    pub unsafe fn get_child(this: *const Self, index: i32) -> Tagged_PreparseData {
        TaggedMember_PreparseData::Relaxed_Load(Self::children_const(this).offset(index as isize))
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, index: i32, value: Tagged_PreparseData, mode: WriteBarrierMode) {
        TaggedMember_PreparseData::Relaxed_Store(
            Self::children(this).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> Tagged_String_ { (*this).inferred_name_.load() }

    #[inline]
    pub unsafe fn set_inferred_name(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).inferred_name_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn preparse_data(this: *const Self) -> Tagged_PreparseData { (*this).preparse_data_.load() }

    #[inline]
    pub unsafe fn set_preparse_data(this: *mut Self, value: Tagged_PreparseData, mode: WriteBarrierMode) {
        TaggedMember_PreparseData::store(
            &raw mut (*this).preparse_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl InterpreterData {
    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> Tagged_BytecodeArray { (*this).bytecode_array_.load() }

    #[inline]
    pub unsafe fn set_bytecode_array(this: *mut Self, value: Tagged_BytecodeArray, mode: WriteBarrierMode) {
        TaggedMember_BytecodeArray_baf2::store(
            &raw mut (*this).bytecode_array_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interpreter_trampoline(this: *const Self) -> Tagged_Code { (*this).interpreter_trampoline_.load() }

    #[inline]
    pub unsafe fn set_interpreter_trampoline(this: *mut Self, value: Tagged_Code, mode: WriteBarrierMode) {
        TaggedMember_Code_144a::store(
            &raw mut (*this).interpreter_trampoline_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn name_or_scope_info(this: *const Self, p1: AcquireLoadTag) -> Tagged_Union_Smi_String__ScopeInfo {
        TaggedMember_Union_Smi_String__ScopeInfo::Acquire_Load(&raw const (*this).name_or_scope_info_)
    }

    #[inline]
    pub unsafe fn set_name_or_scope_info(
        this: *mut Self,
        value: Tagged_Union_Smi_String__ScopeInfo,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_String__ScopeInfo::Release_Store(
            &raw mut (*this).name_or_scope_info_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn script_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_HeapObject {
        TaggedMember_HeapObject::Acquire_Load(&raw const (*this).script_)
    }

    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged_HeapObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::Release_Store(&raw mut (*this).script_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn raw_script(this: *const Self, p1: AcquireLoadTag) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(TaggedMember_HeapObject::Acquire_Load(&raw const (*this).script_).base)
    }

    #[inline]
    pub unsafe fn SetTrustedData(this: *mut Self, value: Tagged_ExposedTrustedObject, mode: WriteBarrierMode) {
        TrustedPointerMember_ExposedTrustedObject_8_13::Release_Store(
            &raw mut (*this).trusted_function_data_,
            this as *mut HeapObject,
            value,
            mode,
        );
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the untrusted data field. Using -1 here as cleared data
        // value allows HasBuiltinId to become quite simple, as it can just check if
        // the untrusted data is a Smi containing a valid builtin ID.
        let kClearedUntrustedFunctionDataValue: i32 = -1;
        TaggedMember_Object::Release_Store(
            &raw mut (*this).untrusted_function_data_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kClearedUntrustedFunctionDataValue).base),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn SetUntrustedData(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::Release_Store(
            &raw mut (*this).untrusted_function_data_,
            this as *mut HeapObject,
            value,
            mode,
        );
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the trusted data field.
        TrustedPointerMember_ExposedTrustedObject_8_13::clear(
            &raw mut (*this).trusted_function_data_,
            this as *mut HeapObject,
        );
    }

    #[inline]
    pub unsafe fn HasTrustedData(this: *const Self) -> bool {
        !TrustedPointerMember_ExposedTrustedObject_8_13::is_empty(&raw const (*this).trusted_function_data_)
    }

    #[inline]
    pub unsafe fn HasUnpublishedTrustedData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        TrustedPointerMember_ExposedTrustedObject_8_13::is_unpublished(
            &raw const (*this).trusted_function_data_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn GetTrustedData_Code_13_13(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        Cast_Code_Code_Tagged(
            TrustedPointerField::ReadTrustedPointerField_13_13(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetTrustedData_UncompiledData_11_11(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_UncompiledData {
        Cast_UncompiledData_85cf(
            TrustedPointerField::ReadTrustedPointerField_11_11(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetTrustedData_WasmCapiFunctionData_9_9(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_WasmCapiFunctionData {
        Cast_d596(
            TrustedPointerField::ReadTrustedPointerField_9_9(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetTrustedData_WasmExportedFunctionData_8_8(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_WasmExportedFunctionData {
        Cast_43da(
            TrustedPointerField::ReadTrustedPointerField_8_8(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetTrustedData_WasmFunctionData_8_9(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_WasmFunctionData {
        Cast_WasmFunctionData_3b8a(
            TrustedPointerField::ReadTrustedPointerField_8_9(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetUntrustedData(this: *const Self) -> Tagged_Object {
        TaggedMember_Object::Acquire_Load(&raw const (*this).untrusted_function_data_)
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged_HeapObject { Self::script_AcquireLoadTag(this, kAcquireLoad) }

    #[inline]
    pub unsafe fn has_script(this: *const Self, tag: AcquireLoadTag) -> bool {
        IsScript_Tagged_HeapObject(Self::script_AcquireLoadTag(this, tag))
    }

    #[inline]
    pub unsafe fn outer_scope_info_or_feedback_metadata(this: *const Self) -> Tagged_487e {
        (*this).outer_scope_info_or_feedback_metadata_.load()
    }

    #[inline]
    pub unsafe fn set_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: Tagged_487e,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_92bb::store(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata(this: *const Self) -> Tagged_487e {
        Self::outer_scope_info_or_feedback_metadata(this)
    }

    #[inline]
    pub unsafe fn set_raw_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: Tagged_487e,
        mode: WriteBarrierMode,
    ) {
        Self::set_outer_scope_info_or_feedback_metadata(this, value, mode);
    }

    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged_487e {
        TaggedMember_92bb::Acquire_Load(&raw const (*this).outer_scope_info_or_feedback_metadata_)
    }

    // Primitive header accessors.
    #[inline]
    pub unsafe fn length(this: *const Self) -> u16 { (*this).length_ }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u16) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn formal_parameter_count(this: *const Self) -> u16 { (*this).formal_parameter_count_ }

    #[inline]
    pub unsafe fn set_formal_parameter_count(this: *mut Self, value: u16) { (*this).formal_parameter_count_ = value; }

    #[inline]
    pub unsafe fn function_token_offset(this: *const Self) -> u16 { (*this).function_token_offset_ }

    #[inline]
    pub unsafe fn set_function_token_offset(this: *mut Self, value: u16) { (*this).function_token_offset_ = value; }

    #[inline]
    pub unsafe fn expected_nof_properties(this: *const Self) -> u8 { (*this).expected_nof_properties_ }

    #[inline]
    pub unsafe fn set_expected_nof_properties(this: *mut Self, value: u8) { (*this).expected_nof_properties_ = value; }

    #[inline]
    pub unsafe fn unique_id(this: *const Self) -> i32 { (*this).unique_id_ }

    #[inline]
    pub unsafe fn set_unique_id(this: *mut Self, value: i32) { (*this).unique_id_ = value; }

    #[inline]
    pub unsafe fn feedback_slot(this: *const Self) -> u16 {
        __atomic_base_u16_0::load(&raw const (*this).feedback_slot_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_feedback_slot(this: *mut Self, value: u16) {
        __atomic_base_u16_0::store(&raw mut (*this).feedback_slot_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn internal_formal_parameter_count_with_receiver(this: *const Self) -> u16 {
        let param_count = Self::formal_parameter_count(this);
        param_count
    }

    #[inline]
    pub unsafe fn IsSloppyNormalJSFunction(this: *const Self) -> bool {
        // TODO(dcarney): Fix the empty scope and push this down into
        //                ScopeInfo::IsSloppyNormalJSFunction.
        Self::kind(this) == function_kind::kNormalFunction && is_sloppy(Self::language_mode(this))
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(this: *const Self) -> u32 {
        ScopeInfo::unused_parameter_bits(Self::scope_info_AcquireLoadTag(this, kAcquireLoad).op_arrow())
    }

    #[inline]
    pub unsafe fn CanOnlyAccessFixedFormalParameters(this: *const Self) -> bool {
        let mut info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::CanOnlyAccessFixedFormalParameters(info.op_arrow());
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

    #[inline]
    pub unsafe fn set_internal_formal_parameter_count(this: *mut Self, value: i32) {
        Self::set_formal_parameter_count(this, value as u16);
    }

    #[inline]
    pub unsafe fn raw_function_token_offset(this: *const Self) -> u16 { Self::function_token_offset(this) }

    #[inline]
    pub unsafe fn set_raw_function_token_offset(this: *mut Self, value: u16) {
        Self::set_function_token_offset(this, value);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> SharedFunctionInfo_Flags {
        __Cr___atomic_base_Flags_0_f7ff6::load(&raw const (*this).flags_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SharedFunctionInfo_Flags, p2: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_f7ff6::store(&raw mut (*this).flags_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        __atomic_base_i32_0::load(&raw const (*this).function_literal_id_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, value: i32, p2: RelaxedStoreTag) {
        __atomic_base_i32_0::store(&raw mut (*this).function_literal_id_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn relaxed_flags(this: *const Self) -> SharedFunctionInfo_Flags { Self::flags(this, kRelaxedLoad) }

    #[inline]
    pub unsafe fn set_relaxed_flags(this: *mut Self, flags: SharedFunctionInfo_Flags) {
        Self::set_flags(this, flags, kRelaxedStore);
    }

    #[inline]
    pub unsafe fn flags2(this: *const Self) -> SharedFunctionInfo_Flags2 { (*this).flags2_ }

    #[inline]
    pub unsafe fn set_flags2(this: *mut Self, value: SharedFunctionInfo_Flags2) { (*this).flags2_ = value; }

    #[inline]
    pub unsafe fn HasSharedName(this: *const Self) -> bool {
        let value = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(value) {
            return ScopeInfo::HasSharedFunctionName(
                Cast_ScopeInfo_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        value.base.op_ne_1_usize(Self::kNoSharedNameSentinel.base)
    }

    #[inline]
    pub unsafe fn Name(this: *const Self) -> Tagged_String_ {
        if !Self::HasSharedName(this) {
            return Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().empty_string());
        }
        let value = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(value) {
            if ScopeInfo::HasFunctionName(
                Cast_ScopeInfo_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) {
                return Cast_String__Union_Smi_String__Tagged(
                    ScopeInfo::FunctionName(
                        Cast_ScopeInfo_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            return Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().empty_string());
        }
        Cast_String__Object_Tagged(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn SetName(this: *mut Self, name: Tagged_String_) {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            ScopeInfo::SetFunctionName(
                Cast_ScopeInfo_Object_Tagged(maybe_scope_info, SourceLocation::CurrentIfDebug()).op_arrow(),
                Tagged_Union_Smi_String_::new_String_(name),
            );
        } else {
            Self::set_name_or_scope_info(
                this,
                Tagged_Union_Smi_String__ScopeInfo::new_String_(name),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::UpdateFunctionMapIndex(this);
    }

    #[inline]
    pub unsafe fn needs_script_context(this: *const Self) -> bool {
        if !Self::is_toplevel(this) {
            return false;
        }
        let info = Self::scope_info_AcquireLoadTag(this, kAcquireLoad);
        ScopeInfo::is_script_scope(info.op_arrow()) && ScopeInfo::ContextLocalCount(info.op_arrow()) > 0
    }

    #[inline]
    pub unsafe fn abstract_code(this: *mut Self, isolate: *mut Isolate) -> Tagged_AbstractCode {
        // TODO(v8:11429): Decide if this return bytecode or baseline code, when the
        // latter is present.
        if Self::HasBytecodeArray(this) {
            Cast_AbstractCode_c297(Self::GetBytecodeArray_Isolate(this, isolate), SourceLocation::CurrentIfDebug())
        } else {
            Cast_AbstractCode_Code_Tagged(Self::GetCode(this, isolate), SourceLocation::CurrentIfDebug())
        }
    }

    #[inline]
    pub unsafe fn function_token_position(this: *const Self) -> i32 {
        let offset = Self::raw_function_token_offset(this) as i32;
        if offset == Self::kFunctionTokenOutOfRange as i32 {
            kNoSourcePosition
        } else {
            Self::StartPosition(this).wrapping_sub(offset)
        }
    }

    pub unsafe fn AreSourcePositionsAvailable_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> bool {
        if (*v8_flags.p()).enable_lazy_source_positions.to_bool() {
            return !Self::HasBytecodeArray(this)
                || BytecodeArray::HasSourcePositionTable(
                    Self::GetBytecodeArray_LocalIsolate(this, isolate).op_arrow(),
                );
        }
        true
    }

    pub unsafe fn GetInlineability_Isolate(
        this: *const Self,
        code_kind: CodeKind,
        isolate: *mut Isolate,
    ) -> SharedFunctionInfo_Inlineability {
        if !IsScript_Tagged_HeapObject(Self::script(this)) {
            return Self::kHasNoScript;
        }
        if Isolate::is_precise_binary_code_coverage(isolate) && !Self::has_reported_binary_coverage(this) {
            // We may miss invocations if this function is inlined.
            return Self::kNeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if Self::HasBuiltinId(this) {
            return Self::kIsBuiltin;
        }
        if !Self::IsUserJavaScript(this) {
            return Self::kIsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !Self::HasBytecodeArray(this) {
            return Self::kHasNoBytecode;
        }
        if BytecodeArray::length(Self::GetBytecodeArray_Isolate(this, isolate).op_arrow())
            > (*v8_flags.p()).max_inlined_bytecode_size.to_i32()
        {
            return Self::kExceedsBytecodeLimit;
        }
        let mutex_guard = MutexGuardIfOffThread_Isolate::new(Isolate::shared_function_info_access(isolate), isolate);
        if Self::HasBreakInfo(this, Isolate::GetMainThreadIsolateUnsafe(isolate)) {
            return Self::kMayContainBreakPoints;
        }
        if Self::optimization_disabled(this, code_kind) {
            return Self::kHasOptimizationDisabled;
        }
        Self::kIsInlineable
    }

    pub unsafe fn GetInlineability_LocalIsolate(
        this: *const Self,
        code_kind: CodeKind,
        isolate: *mut LocalIsolate,
    ) -> SharedFunctionInfo_Inlineability {
        if !IsScript_Tagged_HeapObject(Self::script(this)) {
            return Self::kHasNoScript;
        }
        if LocalIsolate::is_precise_binary_code_coverage(isolate) && !Self::has_reported_binary_coverage(this) {
            // We may miss invocations if this function is inlined.
            return Self::kNeedsBinaryCoverage;
        }
        // Built-in functions are handled by the JSCallReducer.
        if Self::HasBuiltinId(this) {
            return Self::kIsBuiltin;
        }
        if !Self::IsUserJavaScript(this) {
            return Self::kIsNotUserCode;
        }
        // If there is no bytecode array, the function is not compiled, so we don't
        // want to inline.
        if !Self::HasBytecodeArray(this) {
            return Self::kHasNoBytecode;
        }
        if BytecodeArray::length(Self::GetBytecodeArray_LocalIsolate(this, isolate).op_arrow())
            > (*v8_flags.p()).max_inlined_bytecode_size.to_i32()
        {
            return Self::kExceedsBytecodeLimit;
        }
        {
            let mut mutex_guard = rt::room!(MutexGuardIfOffThread_LocalIsolate);
            MutexGuardIfOffThread_LocalIsolate::ctor(
                &raw mut mutex_guard,
                LocalIsolate::shared_function_info_access(isolate),
                isolate,
            );
            let _mutex_guard = rt::guard(&raw mut mutex_guard);
            if Self::HasBreakInfo(this, LocalIsolate::GetMainThreadIsolateUnsafe(isolate)) {
                return Self::kMayContainBreakPoints;
            }
        }
        if Self::optimization_disabled(this, code_kind) {
            return Self::kHasOptimizationDisabled;
        }
        Self::kIsInlineable
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        Self::flags2(this).base.get_BitField_bool_0_1_u8()
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.with_BitField_bool_0_1_u8(value));
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(this: *const Self) -> bool {
        Self::flags2(this).base.get_BitField_bool_1_1_u8()
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.with_BitField_bool_1_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_sparkplug_compiling(this: *const Self) -> bool {
        Self::flags2(this).base.get_BitField_bool_2_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_sparkplug_compiling(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.with_BitField_bool_2_1_u8(value));
    }

    #[inline]
    pub unsafe fn maglev_compilation_failed(this: *const Self) -> bool {
        Self::flags2(this).base.get_BitField_bool_3_1_u8()
    }

    #[inline]
    pub unsafe fn set_maglev_compilation_failed(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.with_BitField_bool_3_1_u8(value));
    }

    #[inline]
    pub unsafe fn function_context_independent_compiled(this: *const Self) -> bool {
        Self::flags2(this).base.get_BitField_bool_7_1_u8()
    }

    #[inline]
    pub unsafe fn set_function_context_independent_compiled(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.with_BitField_bool_7_1_u8(value));
    }

    #[inline]
    pub unsafe fn set_syntax_kind(this: *mut Self, value: FunctionSyntaxKind) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_FunctionSyntaxKind_7_3(value));
    }

    #[inline]
    pub unsafe fn syntax_kind(this: *const Self) -> FunctionSyntaxKind {
        Self::relaxed_flags(this).base.get_BitField_FunctionSyntaxKind_7_3()
    }

    #[inline]
    pub unsafe fn allows_lazy_compilation(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_12_1()
    }

    #[inline]
    pub unsafe fn set_allows_lazy_compilation(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_12_1(value));
    }

    #[inline]
    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_11_1()
    }

    #[inline]
    pub unsafe fn set_has_duplicate_parameters(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_11_1(value));
    }

    #[inline]
    pub unsafe fn native(this: *const Self) -> bool { Self::relaxed_flags(this).base.get_BitField_bool_5_1() }

    #[inline]
    pub unsafe fn set_native(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_5_1(value));
    }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_22_1()
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_22_1(value));
    }

    #[inline]
    pub unsafe fn name_should_print_as_anonymous(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_24_1()
    }

    #[inline]
    pub unsafe fn set_name_should_print_as_anonymous(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_24_1(value));
    }

    #[inline]
    pub unsafe fn has_reported_binary_coverage(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_25_1()
    }

    #[inline]
    pub unsafe fn set_has_reported_binary_coverage(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_25_1(value));
    }

    #[inline]
    pub unsafe fn is_toplevel(this: *const Self) -> bool { Self::relaxed_flags(this).base.get_BitField_bool_26_1() }

    #[inline]
    pub unsafe fn set_is_toplevel(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_26_1(value));
    }

    #[inline]
    pub unsafe fn properties_are_final(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_27_1()
    }

    #[inline]
    pub unsafe fn set_properties_are_final(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_27_1(value));
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_28_1()
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_28_1(value));
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_29_1()
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_29_1(value));
    }

    #[inline]
    pub unsafe fn class_initializer_allows_await(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.get_BitField_bool_30_1()
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.with_BitField_bool_30_1(value));
    }

    #[inline]
    pub unsafe fn optimization_disabled(this: *const Self, kind: CodeKind) -> bool {
        match kind {
            code_kind::MAGLEV => IsTerminalBailoutReasonForMaglev(Self::disabled_optimization_reason(this)),
            code_kind::TURBOFAN_JS => IsTerminalBailoutReasonForTurbofan(Self::disabled_optimization_reason(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn all_optimization_disabled(this: *const Self) -> bool {
        IsTerminalBailoutReason(Self::disabled_optimization_reason(this))
    }

    #[inline]
    pub unsafe fn disabled_optimization_reason(this: *const Self) -> BailoutReason {
        Self::flags(this, kRelaxedLoad).disabled_optimization_reason()
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        construct_language_mode(Self::flags(this, kRelaxedLoad).is_strict())
    }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, language_mode: LanguageMode) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_is_strict(is_strict(language_mode)), kRelaxedStore);
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind { Self::flags(this, kRelaxedLoad).function_kind() }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: FunctionKind) {
        Self::set_flags(
            this,
            Self::flags(this, kRelaxedLoad)
                .with_function_kind(kind)
                .with_is_class_constructor(IsClassConstructor(kind)),
            kRelaxedStore,
        );
        Self::UpdateFunctionMapIndex(this);
    }

    #[inline]
    pub unsafe fn is_wrapped(this: *const Self) -> bool { Self::syntax_kind(this) == function_syntax_kind::kWrapped }

    #[inline]
    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        Self::flags(this, kRelaxedLoad).construct_as_builtin()
    }

    #[inline]
    pub unsafe fn CalculateConstructAsBuiltin(this: *mut Self) {
        let mut uses_builtins_construct_stub: bool = false;
        if Self::HasBuiltinId(this) {
            let id = Self::builtin_id(this);
            if id != builtin::CompileLazy && id != builtin::WasmMethodWrapper && id != builtin::EmptyFunction {
                uses_builtins_construct_stub = true;
            }
        } else if Self::IsApiFunction(this) {
            uses_builtins_construct_stub = true;
        }
        Self::set_flags(
            this,
            Self::flags(this, kRelaxedLoad).with_construct_as_builtin(uses_builtins_construct_stub),
            kRelaxedStore,
        );
    }

    #[inline]
    pub unsafe fn age(this: *const Self) -> u16 {
        __atomic_base_u16_0::load(&raw const (*this).age_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_age(this: *mut Self, value: u16) {
        __atomic_base_u16_0::store(&raw mut (*this).age_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn CompareExchangeAge(this: *mut Self, mut expected_age: u16, new_age: u16) -> u16 {
        __atomic_base_u16_0::compare_exchange_strong(
            &raw mut (*this).age_.base.base,
            &raw mut expected_age,
            new_age,
            memory_order_relaxed,
        );
        expected_age
    }

    #[inline]
    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        // Note: Must be kept in sync with the FastNewClosure builtin.
        let index = (Context::FIRST_FUNCTION_MAP_INDEX as u32)
            .wrapping_add(Self::flags(this, kRelaxedLoad).function_map_index()) as i32;
        index
    }

    #[inline]
    pub unsafe fn set_function_map_index(this: *mut Self, mut index: i32) {
        index = index.wrapping_sub(Context::FIRST_FUNCTION_MAP_INDEX);
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_function_map_index(index as u32), kRelaxedStore);
    }

    #[inline]
    pub unsafe fn UpdateFunctionMapIndex(this: *mut Self) {
        let map_index = Context::FunctionMapIndex(Self::kind(this), Self::HasSharedName(this));
        Self::set_function_map_index(this, map_index);
    }

    #[inline]
    pub unsafe fn DontAdaptArguments(this: *mut Self) {
        if Self::HasBuiltinId(this) {
            let builtin = Self::builtin_id(this);
            if Builtins::KindOf(builtin) as i32 == Builtins::TFJ as i32 {
                let formal_parameter_count = Builtins::GetStackParameterCount(builtin);
                // If we have `kDontAdaptArgumentsSentinel` or no arguments, then we are
                // good. Otherwise this is a mismatch.
                if formal_parameter_count != kDontAdaptArgumentsSentinel as i32
                    && formal_parameter_count != JSParameterCount(0)
                {
                    V8_Fatal(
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
    pub unsafe fn HasScopeInfo(this: *const Self) -> bool { Self::HasScopeInfo_AcquireLoadTag(this, kAcquireLoad) }

    #[inline]
    pub unsafe fn HasScopeInfo_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> bool {
        IsScopeInfo(Self::name_or_scope_info(this, tag).base)
    }

    #[inline]
    pub unsafe fn scope_info_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> Tagged_ScopeInfo {
        let maybe_scope_info = Self::name_or_scope_info(this, tag).base;
        if IsScopeInfo(maybe_scope_info) {
            return Cast_ScopeInfo_Object_Tagged(maybe_scope_info, SourceLocation::CurrentIfDebug());
        }
        Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(GetReadOnlyRoots().empty_scope_info())
    }

    #[inline]
    pub unsafe fn scope_info(this: *const Self) -> Tagged_ScopeInfo {
        Self::scope_info_AcquireLoadTag(this, kAcquireLoad)
    }

    #[inline]
    pub unsafe fn SetScopeInfo(this: *mut Self, scope_info: Tagged_ScopeInfo, mode: WriteBarrierMode) {
        // Move the existing name onto the ScopeInfo.
        let name_or_scope_info = Self::name_or_scope_info(this, kAcquireLoad);
        let mut name = Tagged_Union_Smi_String_::new();
        if IsScopeInfo(name_or_scope_info.base) {
            name = ScopeInfo::FunctionName(
                Cast_ScopeInfo_3ed2(name_or_scope_info, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        } else {
            name = Cast_3567(name_or_scope_info, SourceLocation::CurrentIfDebug());
        }
        // ScopeInfo can get promoted to read-only space. Now that we reuse them after
        // flushing bytecode, we'll actually reinstall read-only scopeinfos on
        // SharedFunctionInfos if they required a context. The read-only scopeinfos
        // should already be fully initialized though, and hence will already have the
        // right FunctionName (and InferredName if relevant).
        if ScopeInfo::FunctionName(scope_info.op_arrow()).base.base.op_ne_1_usize(name.base.base) {
            ScopeInfo::SetFunctionName(scope_info.op_arrow(), name);
        }
        if Self::HasInferredName(this)
            && String_::length(Self::inferred_name(this).op_arrow()) != 0
            && ScopeInfo::InferredFunctionName(scope_info.op_arrow())
                .base
                .op_ne_1_usize(Self::inferred_name(this).base.base)
        {
            ScopeInfo::SetInferredFunctionName(scope_info.op_arrow(), Self::inferred_name(this));
        }
        Self::set_name_or_scope_info(
            this,
            Tagged_Union_Smi_String__ScopeInfo::new_ScopeInfo(scope_info),
            kReleaseStore,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_raw_scope_info(this: *mut Self, scope_info: Tagged_ScopeInfo, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_String__ScopeInfo::store(
            &raw mut (*this).name_or_scope_info_,
            this as *mut HeapObject,
            Tagged_Union_Smi_String__ScopeInfo::new_ScopeInfo(scope_info),
            mode,
        );
    }

    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> Tagged_Union_ScopeInfo_TheHole {
        Cast_026d(Self::raw_outer_scope_info_or_feedback_metadata(this), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool {
        let mut info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::HasOuterScopeInfo(info.op_arrow());
        }
        if Self::is_compiled(this) {
            return false;
        }
        let maybe_outer_info = Self::outer_scope_info(this);
        if IsTheHole_Tagged_HeapObject(maybe_outer_info.base) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn GetOuterScopeInfo(this: *const Self) -> Tagged_ScopeInfo {
        let mut info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::OuterScopeInfo(info.op_arrow());
        }
        Cast_ScopeInfo_bb7e(Self::outer_scope_info(this), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn TryGetScopeInfoForMerge(this: *const Self) -> Tagged_ScopeInfo {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            return Cast_ScopeInfo_Object_Tagged(maybe_scope_info, SourceLocation::CurrentIfDebug());
        }
        let maybe_outer_scope_info_or_feedback = Tagged_Object::new_TaggedImpl_1_usize(
            Self::raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(this, kAcquireLoad).base.base,
        );
        if IsScopeInfo(maybe_outer_scope_info_or_feedback) {
            return Cast_ScopeInfo_Object_Tagged(maybe_outer_scope_info_or_feedback, SourceLocation::CurrentIfDebug());
        }
        Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(GetReadOnlyRoots().empty_scope_info())
    }

    #[inline]
    pub unsafe fn TryGetOuterScopeInfo(this: *const Self) -> Tagged_ScopeInfo {
        let mut scope_info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut scope_info) {
            if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                return ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
            }
            return Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(GetReadOnlyRoots().empty_scope_info());
        }
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"BeforeGetOuterScopeInfo".as_ptr(), __size_: 23 },
        );
        let mut outer_scope_info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_1f02(
            Self::raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(this, kAcquireLoad),
            &raw mut outer_scope_info,
        ) {
            return outer_scope_info;
        }
        Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(GetReadOnlyRoots().empty_scope_info())
    }

    #[inline]
    pub unsafe fn set_outer_scope_info(this: *mut Self, value: Tagged_Union_ScopeInfo_TheHole, mode: WriteBarrierMode) {
        Self::set_raw_outer_scope_info_or_feedback_metadata(
            this,
            Tagged_487e::new_Union_ScopeInfo_TheHole(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn HasFeedbackMetadata(this: *const Self) -> bool {
        let raw = Self::raw_outer_scope_info_or_feedback_metadata(this);
        IsFeedbackMetadata(raw.base)
    }

    #[inline]
    pub unsafe fn feedback_metadata(this: *const Self) -> Tagged_FeedbackMetadata {
        Cast_FeedbackMetadata_ea0c(
            Self::raw_outer_scope_info_or_feedback_metadata(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn feedback_metadata_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_FeedbackMetadata {
        let value = Cast_FeedbackMetadata_ea0c(
            TaggedMember_92bb::Acquire_Load(&raw const (*this).outer_scope_info_or_feedback_metadata_),
            SourceLocation::CurrentIfDebug(),
        );
        value
    }

    #[inline]
    pub unsafe fn set_feedback_metadata(
        this: *mut Self,
        value: Tagged_FeedbackMetadata,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_92bb::Release_Store(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
            this as *mut HeapObject,
            Tagged_487e::new_FeedbackMetadata(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn is_compiled(this: *const Self) -> bool {
        Self::GetUntrustedData(this).base.op_ne_1_usize(Smi::FromEnum_Builtin(builtin::CompileLazy).base)
            && !Self::HasUncompiledData(this, GetCurrentIsolateForSandbox())
    }

    #[inline]
    pub unsafe fn is_compiled_scope_Isolate(this: *const Self, isolate: *mut Isolate) -> IsCompiledScope {
        IsCompiledScope::new_Tagged_SharedFunctionInfo(
            Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn is_compiled_scope_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> IsCompiledScope {
        let mut v_1 = rt::room!(IsCompiledScope);
        IsCompiledScope::ctor(&raw mut v_1, Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this), isolate);
        v_1
    }
}

impl IsCompiledScope {
    #[inline]
    pub unsafe fn new_Tagged_SharedFunctionInfo(shared: Tagged_SharedFunctionInfo, isolate: *mut Isolate) -> Self {
        let mut this = Self { retain_code_: MaybeHandle_HeapObject::new(), is_compiled_: false };
        let mut data_obj =
            SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        let mut code = Tagged_Code::new();
        if TryCast_Code_ac7f(data_obj, &raw mut code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data_obj,
                Code::bytecode_or_interpreter_data(code.op_arrow()),
            );
        }
        // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
        // there is DebugInfo, then it will hold both the debug and original
        // BytecodeArray strongly, so it doesn't matter which of those we hold.
        let mut bytecode = Tagged_BytecodeArray::new();
        if TryCast_BytecodeArray_732f(data_obj, &raw mut bytecode) {
            this.retain_code_ = MaybeHandle_HeapObject::new_BytecodeArray(handle_BytecodeArray(bytecode, isolate));
            this.is_compiled_ = true;
        } else {
            let mut interpreter_data = Tagged_InterpreterData::new();
            if TryCast_InterpreterData_8c70(data_obj, &raw mut interpreter_data) {
                this.retain_code_ = MaybeHandle_HeapObject::new_BytecodeArray(handle_BytecodeArray(
                    InterpreterData::bytecode_array(interpreter_data.op_arrow()),
                    isolate,
                ));
                this.is_compiled_ = true;
            } else if IsUncompiledData(data_obj.base) {
                this.retain_code_ = MaybeHandle_HeapObject::new();
                this.is_compiled_ = false;
            } else {
                this.retain_code_ = MaybeHandle_HeapObject::new();
                this.is_compiled_ = SharedFunctionInfo::is_compiled(shared.op_arrow());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, shared: Tagged_SharedFunctionInfo, isolate: *mut LocalIsolate) {
        (*this).retain_code_ = MaybeHandle_HeapObject::new();
        (*this).is_compiled_ = false;
        let mut data_obj =
            SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_LocalIsolate(isolate));
        let Default_ = IsCompiledScope_ctor_Lambda { this_: this, shared: &raw const shared };
        let mut data = Tagged_TrustedObject::new();
        if TryCast_TrustedObject_f079(data_obj, &raw mut data) {
            let mut code = Tagged_Code::new();
            if TryCast_Code_TrustedObject_Tagged(data, &raw mut code) {
                Tagged_Union_Smi_TrustedObject::op_assign_232c(
                    &raw mut data_obj,
                    Code::bytecode_or_interpreter_data(code.op_arrow()),
                );
            }
            // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
            // there is DebugInfo, then it will hold both the debug and original
            // BytecodeArray strongly, so it doesn't matter which of those we hold.
            let mut bytecode = Tagged_BytecodeArray::new();
            if TryCast_BytecodeArray_b73f(data, &raw mut bytecode) {
                (*this).retain_code_ = MaybeHandle_HeapObject::new_BytecodeArray(
                    LocalHeap::NewPersistentHandle_BytecodeArray(LocalIsolate::heap(isolate), bytecode),
                );
                (*this).is_compiled_ = true;
            } else {
                let mut interpreter_data = Tagged_InterpreterData::new();
                if TryCast_InterpreterData_3adc(data, &raw mut interpreter_data) {
                    (*this).retain_code_ =
                        MaybeHandle_HeapObject::new_BytecodeArray(LocalHeap::NewPersistentHandle_BytecodeArray(
                            LocalIsolate::heap(isolate),
                            InterpreterData::bytecode_array(interpreter_data.op_arrow()),
                        ));
                    (*this).is_compiled_ = true;
                } else if Is_UncompiledData_TrustedObject(data) {
                    (*this).retain_code_ = MaybeHandle_HeapObject::new();
                    (*this).is_compiled_ = false;
                } else {
                    IsCompiledScope_ctor_Lambda::call(&raw const Default_);
                }
            }
        } else {
            IsCompiledScope_ctor_Lambda::call(&raw const Default_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCompiledScope_ctor_Lambda {
    pub this_: *mut IsCompiledScope,
    pub shared: *const Tagged_SharedFunctionInfo,
}

impl IsCompiledScope_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).retain_code_ = MaybeHandle_HeapObject::new();
        (*(*this).this_).is_compiled_ = SharedFunctionInfo::is_compiled((*(*this).shared).op_arrow());
    }
}

impl IsBaselineCompiledScope {
    #[inline]
    pub unsafe fn new(shared: Tagged_SharedFunctionInfo, isolate: *mut Isolate) -> Self {
        let mut this = Self { retain_code_: MaybeHandle_Code::new(), is_compiled_: false };
        let data_obj = SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        let mut code = Tagged_Code::new();
        if TryCast_Code_ac7f(data_obj, &raw mut code) {
            this.retain_code_ = MaybeHandle_Code::new_Code(handle_Code(code, isolate));
            this.is_compiled_ = true;
        }
        this
    }
}

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        ScopeInfo::HasSimpleParameters(Self::scope_info_AcquireLoadTag(this, kAcquireLoad).op_arrow())
    }

    #[inline]
    pub unsafe fn CanCollectSourcePosition(this: *mut Self, isolate: *mut Isolate) -> bool {
        // This function is called during heap iteration and so might see
        // dead-but-inconsistent SFIs, e.g. those referencing an unpublished trusted
        // object, so we need to check for that here.
        (*v8_flags.p()).enable_lazy_source_positions.to_bool()
            && !Self::HasUnpublishedTrustedData(this, IsolateForSandbox::new_Isolate(isolate))
            && Self::HasBytecodeArray(this)
            && !BytecodeArray::HasSourcePositionTable(Self::GetBytecodeArray_Isolate(this, isolate).op_arrow())
    }

    #[inline]
    pub unsafe fn IsApiFunction(this: *const Self) -> bool { IsFunctionTemplateInfo(Self::GetUntrustedData(this)) }

    #[inline]
    pub unsafe fn api_func_data(this: *const Self) -> Tagged_FunctionTemplateInfo {
        Cast_0593(Self::GetUntrustedData(this), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasBytecodeArray(this: *const Self) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        // If the SFI has no trusted data, GetTrustedData() will return Smi::zero().
        if HeapObject::IsSmi_Union_Smi_TrustedObject(data) {
            return false;
        }
        IsBytecodeArray(data.base) || IsInterpreterData(data.base) || IsCode(data.base)
    }

    #[inline]
    pub unsafe fn GetBytecodeArray_Isolate(this: *const Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        let mutex_guard = MutexGuardIfOffThread_Isolate::new(Isolate::shared_function_info_access(isolate), isolate);
        let main_isolate = Isolate::GetMainThreadIsolateUnsafe(isolate);
        Self::GetBytecodeArrayInternal(this, main_isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArray_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> Tagged_BytecodeArray {
        let mut mutex_guard = rt::room!(MutexGuardIfOffThread_LocalIsolate);
        MutexGuardIfOffThread_LocalIsolate::ctor(
            &raw mut mutex_guard,
            LocalIsolate::shared_function_info_access(isolate),
            isolate,
        );
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        let main_isolate = LocalIsolate::GetMainThreadIsolateUnsafe(isolate);
        Self::GetBytecodeArrayInternal(this, main_isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArrayForGC(this: *const Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        Self::GetBytecodeArrayInternal(this, isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArrays(this: *const Self, isolate: *mut Isolate) -> SharedFunctionInfo_BytecodeArrays {
        let mut debug_info = Self::TryGetDebugInfo(this, isolate);
        if debug_info.base.base.base.base.base.has_value()
            && DebugInfo::HasInstrumentedBytecodeArray(
                (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
            )
        {
            return {
                rt::large!(v_1, SharedFunctionInfo_BytecodeArrays);
                *(*v_1).original() = DebugInfo::OriginalBytecodeArray(
                    (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
                    isolate,
                );
                *(*v_1).active() = DebugInfo::DebugBytecodeArray(
                    (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
                    isolate,
                );
                *v_1
            };
        }
        let active = Self::GetActiveBytecodeArray(this, isolate);
        {
            rt::large!(v_2, SharedFunctionInfo_BytecodeArrays);
            *(*v_2).original() = active;
            *(*v_2).active() = active;
            *v_2
        }
    }

    #[inline]
    pub unsafe fn GetBytecodeArrayInternal(this: *const Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        Self::GetBytecodeArrays(this, isolate).original().read_unaligned()
    }

    #[inline]
    pub unsafe fn GetActiveBytecodeArray(this: *const Self, isolate: *mut Isolate) -> Tagged_BytecodeArray {
        let mut data = Self::GetTrustedData(this, IsolateForSandbox::new_Isolate(isolate));
        let mut baseline_code = Tagged_Code::new();
        if TryCast_Code_ac7f(data, &raw mut baseline_code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        }
        let mut bytecode_array = Tagged_BytecodeArray::new();
        if TryCast_BytecodeArray_732f(data, &raw mut bytecode_array) {
            return bytecode_array;
        }
        InterpreterData::bytecode_array(SbxCast_InterpreterData_ba02(data, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn SetActiveBytecodeArray(this: *mut Self, bytecode: Tagged_BytecodeArray, isolate: IsolateForSandbox) {
        if Self::HasInterpreterData(this, isolate) {
            InterpreterData::set_bytecode_array(
                Self::interpreter_data(this, isolate).op_arrow(),
                bytecode,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::overwrite_bytecode_array(this, bytecode);
        }
    }

    #[inline]
    pub unsafe fn set_bytecode_array(this: *mut Self, bytecode: Tagged_BytecodeArray) {
        Self::SetTrustedData(this, Tagged_ExposedTrustedObject::new_BytecodeArray(bytecode), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn overwrite_bytecode_array(this: *mut Self, bytecode: Tagged_BytecodeArray) {
        Self::SetTrustedData(this, Tagged_ExposedTrustedObject::new_BytecodeArray(bytecode), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn InterpreterTrampoline(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        InterpreterData::interpreter_trampoline(Self::interpreter_data(this, isolate).op_arrow())
    }

    #[inline]
    pub unsafe fn HasInterpreterData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let mut data = Self::GetTrustedData(this, isolate);
        let mut baseline_code = Tagged_Code::new();
        if TryCast_Code_ac7f(data, &raw mut baseline_code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        }
        IsInterpreterData(data.base)
    }

    #[inline]
    pub unsafe fn interpreter_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_InterpreterData {
        let mut data = Self::GetTrustedData(this, isolate);
        let mut baseline_code = Tagged_Code::new();
        if TryCast_Code_ac7f(data, &raw mut baseline_code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        }
        SbxCast_InterpreterData_ba02(data, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_interpreter_data(
        this: *mut Self,
        isolate: *mut Isolate,
        interpreter_data: Tagged_InterpreterData,
        mode: WriteBarrierMode,
    ) {
        Self::SetTrustedData(this, Tagged_ExposedTrustedObject::new_InterpreterData(interpreter_data), mode);
    }

    #[inline]
    pub unsafe fn HasBaselineCode(this: *const Self) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        let mut code = Tagged_Code::new();
        if TryCast_Code_ac7f(data, &raw mut code) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn baseline_code(this: *const Self, tag: AcquireLoadTag) -> Tagged_Code {
        let isolate = GetCurrentIsolateForSandbox();
        let code = Self::GetTrustedData_Code_13_13(this, isolate);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::BASELINE");
        code
    }

    #[inline]
    pub unsafe fn set_baseline_code(
        this: *mut Self,
        baseline_code: Tagged_Code,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        Self::SetTrustedData(this, Tagged_ExposedTrustedObject::new_Code(baseline_code), mode);
    }

    #[inline]
    pub unsafe fn FlushBaselineCode(this: *mut Self) {
        let new_data = Tagged_TrustedObject::new_2253(Code::bytecode_or_interpreter_data(
            Self::baseline_code(this, kAcquireLoad).op_arrow(),
        ));
        Self::SetTrustedData(this, TrustedCast_fa59(new_data, SourceLocation::CurrentIfDebug()), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn HasWasmFunctionData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsWasmFunctionData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn HasWasmExportedFunctionData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsWasmExportedFunctionData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn HasWasmCapiFunctionData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsWasmCapiFunctionData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn HasWasmResumeData(this: *const Self) -> bool { IsWasmResumeData(Self::GetUntrustedData(this)) }

    #[inline]
    pub unsafe fn wasm_function_data(this: *const Self) -> Tagged_WasmFunctionData {
        // TODO(saelo): It would be nicer if the caller provided an
        // IsolateForSandbox.
        let isolate = GetCurrentIsolateForSandbox();
        Self::GetTrustedData_WasmFunctionData_8_9(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data(this: *const Self) -> Tagged_WasmExportedFunctionData {
        let isolate = GetCurrentIsolateForSandbox();
        Self::GetTrustedData_WasmExportedFunctionData_8_8(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data(this: *const Self) -> Tagged_WasmCapiFunctionData {
        let isolate = GetCurrentIsolateForSandbox();
        Self::GetTrustedData_WasmCapiFunctionData_9_9(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_resume_data(this: *const Self) -> Tagged_WasmResumeData {
        Cast_WasmResumeData_Object_Tagged(Self::GetUntrustedData(this), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasBuiltinId(this: *const Self) -> bool {
        let data = Self::GetUntrustedData(this);
        HeapObject::IsSmi_Object(data) && Builtins::IsBuiltinId(Smi::ToInt(data))
    }

    #[inline]
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        let id = Smi::ToInt(Self::GetUntrustedData(this));
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Builtins::IsBuiltinId(id), V8_Fatal, c"Builtins::IsBuiltinId(id)");
        Builtins::FromInt(id)
    }

    #[inline]
    pub unsafe fn set_builtin_id(this: *mut Self, builtin: Builtin) {
        Self::SetUntrustedData(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(builtin).base),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn HasUncompiledData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsUncompiledData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_UncompiledData {
        Self::GetTrustedData_UncompiledData_11_11(this, isolate)
    }

    #[inline]
    pub unsafe fn set_uncompiled_data(this: *mut Self, uncompiled_data: Tagged_UncompiledData, mode: WriteBarrierMode) {
        Self::SetTrustedData(this, Tagged_ExposedTrustedObject::new_UncompiledData(uncompiled_data), mode);
    }

    #[inline]
    pub unsafe fn HasUncompiledDataWithPreparseData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsUncompiledDataWithPreparseData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_UncompiledDataWithPreparseData {
        let data = Self::uncompiled_data(this, isolate);
        // TODO(saelo): this SBXCHECK is needed because our type tags don't currently
        // support type hierarchies.
        SbxCast_f1e5(data, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasUncompiledDataWithoutPreparseData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsUncompiledDataWithoutPreparseData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn ClearPreparseData(this: *mut Self, isolate: IsolateForSandbox) {
        let data = Self::uncompiled_data_with_preparse_data(this, isolate);
        // Trim off the pre-parsed scope data from the uncompiled data by swapping the
        // map, leaving only an uncompiled data without pre-parsed scope.
        let no_gc = DisallowGarbageCollection::new();
        let heap = Isolate::heap(Isolate::Current());
        // We are basically trimming that object to its supertype, so recorded slots
        // within the object don't need to be invalidated.
        Heap::NotifyObjectLayoutChange(
            heap,
            data.base,
            &raw const no_gc,
            InvalidateRecordedSlots::new(false),
            InvalidateExternalPointerSlots::new(false),
            0,
        );
        // Fill the remaining space with filler and clear slots in the trimmed area.
        let old_size = HeapObject::Size(&raw const (*data.op_arrow()).base.base.base.base);
        Heap::NotifyObjectSizeChange(
            heap,
            data.base,
            old_size,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            ClearRecordedSlots::new(true),
        );
        // Swap the map.
        HeapObject::set_map_Isolate(
            &raw mut (*data.op_arrow()).base.base.base.base,
            Heap::isolate(heap),
            Tagged_Map::new_ReadOnly_Map(GetReadOnlyRoots().uncompiled_data_without_preparse_data_map()),
            kReleaseStore,
        );
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn InitAfterBytecodeFlush(
        this: *mut Self,
        isolate: *mut Isolate,
        inferred_name: Tagged_String_,
        start_position: i32,
        end_position: i32,
        gc_notify_updated_slot: *mut __Cr_function_fn_667c0,
    ) {
        Self::set_inferred_name(this, inferred_name, UPDATE_WRITE_BARRIER);
        __Cr_function_fn_667c0::call(
            gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).inferred_name_ as *const TaggedImpl_0_u32),
            inferred_name.base,
        );
        Self::set_start_position(this, start_position);
        Self::set_end_position(this, end_position);
        ExposedTrustedObject::InitAndPublish(this as *mut ExposedTrustedObject, isolate);
    }
}

impl SharedFunctionInfo {
    #[inline]
    pub unsafe fn HasInferredName(this: *mut Self) -> bool {
        let scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(scope_info) {
            return ScopeInfo::HasInferredFunctionName(
                Cast_ScopeInfo_Object_Tagged(scope_info, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        Self::HasUncompiledData(this, GetCurrentIsolateForSandbox())
    }

    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> Tagged_String_ {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            let scope_info = Cast_ScopeInfo_Object_Tagged(maybe_scope_info, SourceLocation::CurrentIfDebug());
            if ScopeInfo::HasInferredFunctionName(scope_info.op_arrow()) {
                let name = ScopeInfo::InferredFunctionName(scope_info.op_arrow());
                if IsString(name) {
                    return Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug());
                }
            }
        } else {
            let isolate = GetCurrentIsolateForSandbox();
            if Self::HasUncompiledData(this, isolate) {
                return UncompiledData::inferred_name(Self::uncompiled_data(this, isolate).op_arrow());
            }
        }
        Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().empty_string())
    }

    #[inline]
    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool {
        let script_obj = Tagged_Object::new_TaggedImpl_1_usize(Self::script(this).base);
        if IsUndefined(script_obj) {
            return false;
        }
        let script = Cast_Script_Object_Tagged(script_obj, SourceLocation::CurrentIfDebug());
        Script::IsUserJavaScript(script.op_arrow())
    }

    #[inline]
    pub unsafe fn IsSubjectToDebugging(this: *const Self) -> bool {
        if Self::HasWasmExportedFunctionData(this, GetCurrentIsolateForSandbox()) {
            return false;
        }
        Self::IsUserJavaScript(this)
    }

    #[inline]
    pub unsafe fn CanDiscardCompiled(this: *const Self, out_data: *mut Tagged_a326) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        // If the SFI has no trusted data, GetTrustedData() will return Smi::zero().
        if HeapObject::IsSmi_Union_Smi_TrustedObject(data) {
            return false;
        }
        let mut discardable_data = Tagged_a326::new();
        if !TryCast_f874(data, &raw mut discardable_data) {
            return false;
        }
        if !out_data.is_null() {
            *out_data = discardable_data;
        }
        true
    }

    #[inline]
    pub unsafe fn is_class_constructor(this: *const Self) -> bool {
        Self::flags(this, kRelaxedLoad).is_class_constructor()
    }

    #[inline]
    pub unsafe fn set_are_properties_final(this: *mut Self, value: bool) {
        if Self::is_class_constructor(this) {
            Self::set_properties_are_final(this, value);
        }
    }

    #[inline]
    pub unsafe fn are_properties_final(this: *const Self) -> bool {
        let bit = Self::properties_are_final(this);
        bit && Self::is_class_constructor(this)
    }
}

impl SharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Tagged_SharedFunctionInfo { (*this).shared_info_.load() }

    #[inline]
    pub unsafe fn set_shared_info(this: *mut Self, value: Tagged_SharedFunctionInfo, mode: WriteBarrierMode) {
        TaggedMember_SharedFunctionInfo::store(&raw mut (*this).shared_info_, &raw mut (*this).base.base, value, mode);
    }
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn block_ids(this: *const Self) -> Tagged_ByteArray { (*this).block_ids_.load() }

    #[inline]
    pub unsafe fn set_block_ids(this: *mut Self, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        TaggedMember_ByteArray::store(&raw mut (*this).block_ids_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> Tagged_ByteArray { (*this).counts_.load() }

    #[inline]
    pub unsafe fn set_counts(this: *mut Self, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        TaggedMember_ByteArray::store(&raw mut (*this).counts_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn branches(this: *const Self) -> Tagged_ByteArray { (*this).branches_.load() }

    #[inline]
    pub unsafe fn set_branches(this: *mut Self, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        TaggedMember_ByteArray::store(&raw mut (*this).branches_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_String_ { (*this).name_.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).name_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> Tagged_String_ { (*this).schedule_.load() }

    #[inline]
    pub unsafe fn set_schedule(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).schedule_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> Tagged_String_ { (*this).code_.load() }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).code_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> Tagged_Smi { (*this).hash_.load() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_Smi::store(&raw mut (*this).hash_, this as *mut HeapObject, value, SKIP_WRITE_BARRIER);
    }
}

impl SharedFunctionInfo {
    pub unsafe fn GetTrustedData(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Union_Smi_TrustedObject {
        TrustedCast_8714(
            TrustedPointerMember_ExposedTrustedObject_8_13::load_if_published(
                &raw const (*this).trusted_function_data_,
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn Hash(this: *mut Self) -> u32 {
        // Hash SharedFunctionInfo based on its start position and script id. Note: we
        // don't use the function's literal id since getting that is slow for compiled
        // functions.
        let start_pos = Self::StartPosition(this);
        let script_id: i32 = if IsScript_Tagged_HeapObject(Self::script(this)) {
            Script::id(Cast_Script_HeapObject_Tagged(Self::script(this), SourceLocation::CurrentIfDebug()).op_arrow())
        } else {
            0
        };
        hash_combine_i32_i32(start_pos, &raw const script_id) as u32
    }

    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, unique_id: i32) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data_ = TrustedPointerMember_ExposedTrustedObject_8_13::new();
        TaggedMember_Object::ctor(&raw mut (*this).untrusted_function_data_, Smi::FromEnum_Builtin(builtin::Illegal));
        TaggedMember_Union_Smi_String__ScopeInfo::ctor(
            &raw mut (*this).name_or_scope_info_,
            Self::kNoSharedNameSentinel,
        );
        TaggedMember_92bb::ctor_TheHole(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
            AllocationWitness::roots(witness).the_hole_value(),
        );
        TaggedMember_HeapObject::ctor_Undefined(
            &raw mut (*this).script_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        (*this).length_ = 0;
        (*this).formal_parameter_count_ = JSParameterCount(0) as u16;
        (*this).function_token_offset_ = 0;
        (*this).expected_nof_properties_ = 0;
        (*this).flags2_ = SharedFunctionInfo_Flags2::new();
        (*this).flags_ = __Cr_atomic_Flags_fcb00::new(SharedFunctionInfo_Flags::new().with_construct_as_builtin(true));
        (*this).function_literal_id_ = atomic_i32::new_i32(kInvalidInfoId);
        (*this).unique_id_ = unique_id;
        (*this).age_ = atomic_u16::new(0);
        (*this).feedback_slot_ = atomic_u16::new(0);
        Self::UpdateFunctionMapIndex(this);
    }

    pub unsafe fn ctor_Tagged_SharedFunctionInfo(
        this: *mut Self,
        witness: *const AllocationWitness,
        other: Tagged_SharedFunctionInfo,
        isolate: IsolateForSandbox,
    ) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data_ = TrustedPointerMember_ExposedTrustedObject_8_13::new();
        TaggedMember_Object::ctor(&raw mut (*this).untrusted_function_data_, Smi::FromEnum_Builtin(builtin::Illegal));
        TaggedMember_Union_Smi_String__ScopeInfo::ctor(
            &raw mut (*this).name_or_scope_info_,
            Self::kNoSharedNameSentinel,
        );
        (*this).outer_scope_info_or_feedback_metadata_ = TaggedMember_92bb::new();
        (*this).script_ = TaggedMember_HeapObject::new();
        (*this).length_ = 0;
        (*this).formal_parameter_count_ = JSParameterCount(0) as u16;
        (*this).function_token_offset_ = 0;
        (*this).expected_nof_properties_ = 0;
        (*this).flags2_ = SharedFunctionInfo_Flags2::new();
        (*this).flags_ = __Cr_atomic_Flags_fcb00::new(SharedFunctionInfo_Flags::new().with_construct_as_builtin(true));
        (*this).function_literal_id_ = atomic_i32::new_i32(kInvalidInfoId);
        (*this).age_ = atomic_u16::new(0);
        (*this).feedback_slot_ = atomic_u16::new(0);
        Self::CopyFrom(this, other, isolate);
    }

    // LINT.IfChange(GetSharedFunctionInfoCode)
    pub unsafe fn GetCode(this: *const Self, isolate: *mut Isolate) -> Tagged_Code {
        if Self::HasTrustedData(this) {
            let trusted_data = Self::GetTrustedData(this, IsolateForSandbox::new_Isolate(isolate));
            if IsBytecodeArray(trusted_data.base) {
                return Builtins::code(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline);
            }
            let mut code = Tagged_Code::new();
            if TryCast_Code_ac7f(trusted_data, &raw mut code) {
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::BASELINE);
                rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::BASELINE");
                return code;
            }
            if IsInterpreterData(trusted_data.base) {
                let mut code = Self::InterpreterTrampoline(this, IsolateForSandbox::new_Isolate(isolate));
                return code;
            }
            if IsUncompiledData(trusted_data.base) {
                return Builtins::code(Isolate::builtins(isolate), builtin::CompileLazy);
            }
            rt::check!(!IsWasmFunctionData(trusted_data.base), V8_Fatal, c"!IsWasmFunctionData(trusted_data)");
        } else {
            let untrusted_data = Self::GetUntrustedData(this);
            if HeapObject::IsSmi_Object(untrusted_data) {
                return Builtins::code(Isolate::builtins(isolate), Self::builtin_id(this));
            }
            if IsFunctionTemplateInfo(untrusted_data) {
                return Builtins::code(Isolate::builtins(isolate), builtin::HandleApiCallOrConstruct);
            }
            if IsWasmResumeData(untrusted_data) {
                if WasmResumeData::on_resume(
                    Cast_WasmResumeData_Object_Tagged(untrusted_data, SourceLocation::CurrentIfDebug()).op_arrow(),
                ) == on_resume::kContinue
                {
                    return Builtins::code(Isolate::builtins(isolate), builtin::WasmResume);
                } else {
                    return Builtins::code(Isolate::builtins(isolate), builtin::WasmReject);
                }
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SharedFunctionInfo_ScriptIterator {
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, script: Tagged_Script) {
        Self::ctor(this, handle_WeakFixedArray(Script::infos(script.op_arrow()), isolate));
    }

    pub unsafe fn ctor(this: *mut Self, infos: Handle_WeakFixedArray) {
        (*this).infos_ = infos;
        (*this).index_ = 0;
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_SharedFunctionInfo {
        let infos_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*(*this).infos_.op_arrow().op_arrow()).base.base,
        ));
        while (*this).index_ < infos_len {
            let raw = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                (*this).infos_.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                {
                    let v_1 = (*this).index_;
                    (*this).index_ = v_1.wrapping_add(1);
                    v_1
                },
            );
            let mut heap_object = Tagged_HeapObject::new();
            if !raw.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object)
                || !IsSharedFunctionInfo_Tagged_HeapObject(heap_object)
            {
                continue;
            }
            return Cast_d483(heap_object, SourceLocation::CurrentIfDebug());
        }
        Tagged_SharedFunctionInfo::new()
    }

    pub unsafe fn Reset(this: *mut Self, isolate: *mut Isolate, script: Tagged_Script) {
        (*this).infos_ = handle_WeakFixedArray(Script::infos(script.op_arrow()), isolate);
        (*this).index_ = 0;
    }
}

impl SharedFunctionInfo {
    pub unsafe fn SetScript(
        this: *mut Self,
        isolate: IsolateForSandbox,
        roots: ReadOnlyRoots,
        script_object: Tagged_HeapObject,
        function_literal_id: i32,
        reset_preparsed_scope_data: bool,
    ) {
        if Self::script(this).base.op_eq_1_usize(script_object.base) {
            return;
        }
        if reset_preparsed_scope_data && Self::HasUncompiledDataWithPreparseData(this, isolate) {
            Self::ClearPreparseData(this, isolate);
        }
        // Add shared function info to new script's list. If a collection occurs,
        // the shared function info may be temporarily in two lists.
        // This is okay because the gc-time processing of these lists can tolerate
        // duplicates.
        if IsScript_Tagged_HeapObject(script_object) {
            let script = Cast_Script_HeapObject_Tagged(script_object, SourceLocation::CurrentIfDebug());
            let list = Script::infos(script.op_arrow());
            // Release-store: this SFI was just allocated and initialised; the infos()
            // array is read concurrently by
            // BackgroundMergeTask::BeginMergeInBackground.
            TaggedArrayBase_WeakFixedArray_MaybeObject::set_ReleaseStoreTag(
                list.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                function_literal_id as u32,
                Tagged_MaybeObject::new_Weak_SharedFunctionInfo(MakeWeak_SharedFunctionInfo(
                    Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this),
                )),
                kReleaseStore,
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
        } else {
            // Remove shared function info from old script's list.
            let old_script = Cast_Script_HeapObject_Tagged(Self::script(this), SourceLocation::CurrentIfDebug());
            let list = Script::infos(old_script.op_arrow());
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                list.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                function_literal_id as u32,
                Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
        }
        // Finally set new script.
        Self::set_script(this, script_object, kReleaseStore, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn CopyFrom(this: *mut Self, other: Tagged_SharedFunctionInfo, isolate: IsolateForSandbox) {
        Self::set_name_or_scope_info(
            this,
            Self::name_or_scope_info(other.op_arrow(), kAcquireLoad),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_outer_scope_info_or_feedback_metadata(
            this,
            Self::outer_scope_info_or_feedback_metadata(other.op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_script(
            this,
            Self::script_AcquireLoadTag(other.op_arrow(), kAcquireLoad),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_length(this, Self::length(other.op_arrow()));
        Self::set_formal_parameter_count(this, Self::formal_parameter_count(other.op_arrow()));
        Self::set_function_token_offset(this, Self::function_token_offset(other.op_arrow()));
        Self::set_expected_nof_properties(this, Self::expected_nof_properties(other.op_arrow()));
        Self::set_flags2(this, Self::flags2(other.op_arrow()));
        Self::set_flags(this, Self::flags(other.op_arrow(), kRelaxedLoad), kRelaxedStore);
        Self::set_function_literal_id(this, Self::function_literal_id(other.op_arrow(), kRelaxedLoad), kRelaxedStore);
        Self::set_unique_id(this, Self::unique_id(other.op_arrow()));
        Self::set_age(this, 0);
        // Install code last to ensure that the entire SFI is properly initialized if
        // it's compiled.
        if Self::HasTrustedData(other.op_arrow()) {
            Self::SetTrustedData(
                this,
                TrustedCast_9c58(Self::GetTrustedData(other.op_arrow(), isolate), SourceLocation::CurrentIfDebug()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::SetUntrustedData(this, Self::GetUntrustedData(other.op_arrow()), UPDATE_WRITE_BARRIER);
        }
        Self::set_feedback_slot(this, Self::feedback_slot(other.op_arrow()));
    }

    pub unsafe fn HasDebugInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasDebugInfo(Isolate::debug(isolate), Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this))
    }

    // Needs to be kept in sync with Scope::UniqueIdInScript and
    // ScopeInfo::UniqueIdInScript.
    pub unsafe fn UniqueIdInScript(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::function_literal_id(this, kRelaxedLoad) == kFunctionLiteralIdTopLevel {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if Self::syntax_kind(this) == function_syntax_kind::kWrapped {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        Self::StartPosition(this).wrapping_add(IsDefaultConstructor(Self::kind(this)) as i32)
    }

    pub unsafe fn GetDebugInfo(this: *const Self, isolate: *mut Isolate) -> Tagged_DebugInfo {
        *optional_Tagged_DebugInfo::__Cr_value_64084(&mut Debug::TryGetDebugInfo(
            Isolate::debug(isolate),
            Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this),
        ))
    }

    pub unsafe fn TryGetDebugInfo(this: *const Self, isolate: *mut Isolate) -> optional_Tagged_DebugInfo {
        Debug::TryGetDebugInfo(Isolate::debug(isolate), Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this))
    }

    pub unsafe fn HasBreakInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasBreakInfo(Isolate::debug(isolate), Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this))
    }

    pub unsafe fn BreakAtEntry(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::BreakAtEntry(Isolate::debug(isolate), Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this))
    }

    pub unsafe fn HasCoverageInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasCoverageInfo(Isolate::debug(isolate), Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this))
    }

    pub unsafe fn GetCoverageInfo(this: *const Self, isolate: *mut Isolate) -> Tagged_CoverageInfo {
        Cast_CoverageInfo_8021(
            DebugInfo::coverage_info(Self::GetDebugInfo(this, isolate).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn DebugNameCStr(this: *const Self) -> unique_ptr_i8_array {
        if Self::HasWasmExportedFunctionData(this, GetCurrentIsolateForSandbox()) {
            return WasmExportedFunction::GetDebugName(WasmInternalFunction::sig(
                WasmFunctionData::internal(
                    Self::wasm_exported_function_data(this).op_arrow() as *const WasmFunctionData
                )
                .op_arrow(),
            ));
        }
        let mut function_name = Self::Name(this);
        if String_::length(function_name.op_arrow()) == 0 {
            function_name = Self::inferred_name(this);
        }
        String_::ToCString(function_name.op_arrow(), std::ptr::null_mut::<usize>())
    }

    // static
    pub unsafe fn DebugName(
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
        allow_allocation: AllowAllocation,
    ) -> Handle_String_ {
        if Self::HasWasmExportedFunctionData(
            shared.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) && *AllowAllocation::to_bool_ref(&raw const allow_allocation)
        {
            return Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(
                    rt::scoped(Self::DebugNameCStr(shared.op_arrow().op_arrow().op_arrow())).0.get(),
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked();
        }
        let function_kind = Self::kind(shared.op_arrow().op_arrow().op_arrow());
        if IsClassInitializerFunction(function_kind) {
            return Handle_String_::new_InternalizedString(if IsClassInstanceInitializerFunction(function_kind) {
                FactoryBase_Factory::instance_members_initializer_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )
            } else {
                FactoryBase_Factory::static_initializer_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)
            });
        }
        let mut function_name = Self::Name(shared.op_arrow().op_arrow().op_arrow());
        if String_::length(function_name.op_arrow()) == 0 {
            function_name = Self::inferred_name(shared.op_arrow().op_arrow().op_arrow());
        }
        handle_String_(function_name, isolate)
    }

    pub unsafe fn PassesFilter(this: *mut Self, raw_filter: *const i8) -> bool {
        // Filters are almost always "*", so check for that and exit quickly.
        if *raw_filter.add(0) as u8 == b'*' && *raw_filter.add(1) == 0 {
            return true;
        }
        PassesFilter(
            string_view::__Cr_new_i8_ptr_1bb49(rt::scoped(Self::DebugNameCStr(this)).0.get()),
            string_view::__Cr_new_i8_ptr_1bb49(raw_filter),
        )
    }

    pub unsafe fn HasSourceCode(this: *const Self) -> bool {
        !IsUndefined_Tagged_HeapObject(Self::script(this))
            && !IsUndefined_Tagged_HeapObject(
                Script::source(
                    Cast_Script_HeapObject_Tagged(Self::script(this), SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .base,
            )
            && String_::length(
                Cast_String__c240(
                    Script::source(
                        Cast_Script_HeapObject_Tagged(Self::script(this), SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) > 0
    }

    pub unsafe fn DiscardCompiledMetadata(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: *mut __Cr_function_fn_667c0,
    ) {
        if Self::HasFeedbackMetadata(this) {
            if (*v8_flags.p()).trace_flush_code.to_bool() {
                let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
                let _scope = rt::guard(&raw mut scope);
                PrintF__IO_FILE_ptr(
                    CodeTracer_Scope::file(&raw const scope),
                    c"[discarding compiled metadata for ".as_ptr(),
                    rt::va!(),
                );
                ShortPrint__IO_FILE_ptr(
                    Tagged_Object::new_HeapObject_ptr(this as *const HeapObject),
                    CodeTracer_Scope::file(&raw const scope),
                );
                PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
            }
            if ScopeInfo::HasOuterScopeInfo(Self::scope_info(this).op_arrow()) {
                let outer_scope_info = ScopeInfo::OuterScopeInfo(Self::scope_info(this).op_arrow());
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                Self::set_raw_outer_scope_info_or_feedback_metadata(
                    this,
                    Tagged_487e::new_ScopeInfo(outer_scope_info),
                    UPDATE_WRITE_BARRIER,
                );
                __Cr_function_fn_667c0::call(
                    gc_notify_updated_slot,
                    Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                    HeapObject::RawField(
                        this as *const HeapObject,
                        offset_of!(Self, outer_scope_info_or_feedback_metadata_) as i32,
                    ),
                    outer_scope_info.base,
                );
            } else {
                // Raw setter to avoid validity checks, since we're performing the unusual
                // task of decompiling.
                Self::set_raw_outer_scope_info_or_feedback_metadata(
                    this,
                    Tagged_487e::new_ReadOnly_TheHole(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
    }

    // static
    pub unsafe fn DiscardCompiled(isolate: *mut Isolate, shared_info: DirectHandle_SharedFunctionInfo) {
        let inferred_name_val = Handle_String_::new_Tagged_String__Isolate_ptr(
            Self::inferred_name(shared_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let start_position = Self::StartPosition(shared_info.op_arrow().op_arrow().op_arrow());
        let end_position = Self::EndPosition(shared_info.op_arrow().op_arrow().op_arrow());
        let mut data = MaybeDirectHandle_UncompiledData::new();
        if !Self::HasUncompiledDataWithPreparseData(
            shared_info.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            // Create a new UncompiledData, without pre-parsed scope.
            data =
                MaybeDirectHandle_UncompiledData::new_0d02(FactoryBase_Factory::NewUncompiledDataWithoutPreparseData(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    DirectHandle_String_::new_String_(inferred_name_val),
                    start_position,
                    end_position,
                ));
        }
        // If the GC runs after changing one but not both fields below, it could see
        // the SharedFunctionInfo in an unexpected state.
        {
            rt::large_temp!(t_1, __Cr_function_fn_667c0);
            Self::DiscardCompiledMetadata(shared_info.op_arrow().op_arrow().op_arrow(), isolate, {
                __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_8b724(
                    t_1.p(),
                    SharedFunctionInfo_Lambda { _empty: 0 },
                );
                t_1.live()
            });
        }
        // Replace compiled data with a new UncompiledData object.
        if Self::HasUncompiledDataWithPreparseData(
            shared_info.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            // If this is uncompiled data with a pre-parsed scope data, we can just
            // clear out the scope data and keep the uncompiled data.
            Self::ClearPreparseData(
                shared_info.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            );
        } else {
            // Update the function data to point to the UncompiledData without preparse
            // data created above. Use the raw function data setter to avoid validity
            // checks, since we're performing the unusual task of decompiling.
            Self::SetTrustedData(
                shared_info.op_arrow().op_arrow().op_arrow(),
                Tagged_ExposedTrustedObject::new_UncompiledData(data.ToHandleChecked().op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    // static
    pub unsafe fn GetSourceCode(isolate: *mut Isolate, shared: DirectHandle_SharedFunctionInfo) -> DirectHandle_Object {
        if !Self::HasSourceCode(shared.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let source = Handle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__c240(
                Script::source(
                    Cast_Script_HeapObject_Tagged(
                        Self::script(shared.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        DirectHandle_Object::new_String_(Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            source,
            Self::StartPosition(shared.op_arrow().op_arrow().op_arrow()) as u32,
            Self::EndPosition(shared.op_arrow().op_arrow().op_arrow()) as u32,
        ))
    }

    // static
    pub unsafe fn GetSourceCodeHarmony(
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
    ) -> Handle_Object {
        if !Self::HasSourceCode(shared.op_arrow().op_arrow().op_arrow()) {
            return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let script_source = Handle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__c240(
                Script::source(
                    Cast_Script_HeapObject_Tagged(
                        Self::script(shared.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let start_pos = Self::function_token_position(shared.op_arrow().op_arrow().op_arrow());
        let source = Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            script_source,
            start_pos as u32,
            Self::EndPosition(shared.op_arrow().op_arrow().op_arrow()) as u32,
        );
        if !Self::is_wrapped(shared.op_arrow().op_arrow().op_arrow()) {
            return Handle_Object::new_String_(source);
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendCStringLiteral_10(&raw mut builder, c"function ".as_ptr() as *const [i8; 10]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Self::Name(shared.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
        );
        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'(');
        let args = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Script::wrapped_arguments(
                Cast_Script_HeapObject_Tagged(
                    Self::script(shared.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            isolate,
        );
        let argc = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*args.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..argc {
            if i > 0 {
                IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut builder, c", ".as_ptr() as *const [i8; 3]);
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                &raw mut builder,
                DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                    Cast_String__Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            args.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        }
        IncrementalStringBuilder::AppendCStringLiteral_5(&raw mut builder, c") {\n".as_ptr() as *const [i8; 5]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            DirectHandle_String_::new_String_(source),
        );
        IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut builder, c"\n}".as_ptr() as *const [i8; 3]);
        let mut result = DirectHandle_String_::new();
        if IncrementalStringBuilder::Finish(&raw mut builder, kDontThrow).ToHandle_String_(&raw mut result) {
            return Handle_Object::new_String_(indirect_handle_String__Isolate_ptr(result, isolate));
        }
        // This should be extremely rare (only when {source} is close to
        // String::kMaxLength), but it is reachable.
        Handle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"<too long to print>".as_ptr(),
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn SourceSize(this: *mut Self) -> i32 { Self::EndPosition(this).wrapping_sub(Self::StartPosition(this)) }
}

// Output the source code without any allocation in the heap.
pub unsafe fn op_shl_SourceCodeOf_ref(os: *mut ostream, v: *const SourceCodeOf) -> *mut ostream {
    let s = (*v).value;
    // For some native functions there is no source.
    if !SharedFunctionInfo::HasSourceCode(s.op_arrow()) {
        return op_shl_char_traits_i8_i8_ptr(os, c"<No Source>".as_ptr());
    }
    // Get the source for the script which this function came from.
    // Don't use Cast<String> because we don't want more assertion errors while
    // we are already creating a stack dump.
    let script_source = UncheckedCast_String__Union_String__Undefined(Script::source(
        Cast_Script_HeapObject_Tagged(SharedFunctionInfo::script(s.op_arrow()), SourceLocation::CurrentIfDebug())
            .op_arrow(),
    ));
    if !SharedFunctionInfo::is_toplevel(s.op_arrow()) {
        op_shl_char_traits_i8_i8_ptr(os, c"function ".as_ptr());
        let name = SharedFunctionInfo::Name(s.op_arrow());
        if String_::length(name.op_arrow()) > 0 {
            String_::PrintUC16(name.op_arrow(), os, 0, -1);
        }
    }
    let len: i32 =
        SharedFunctionInfo::EndPosition(s.op_arrow()).wrapping_sub(SharedFunctionInfo::StartPosition(s.op_arrow()));
    if len <= (*v).max_length || (*v).max_length < 0 {
        String_::PrintUC16(
            script_source.op_arrow(),
            os,
            SharedFunctionInfo::StartPosition(s.op_arrow()),
            SharedFunctionInfo::EndPosition(s.op_arrow()),
        );
        os
    } else {
        String_::PrintUC16(
            script_source.op_arrow(),
            os,
            SharedFunctionInfo::StartPosition(s.op_arrow()),
            SharedFunctionInfo::StartPosition(s.op_arrow()).wrapping_add((*v).max_length),
        );
        op_shl_char_traits_i8_i8_ptr(os, c"...\n".as_ptr())
    }
}

impl SharedFunctionInfo {
    pub unsafe fn DisableOptimization(this: *mut Self, isolate: *mut Isolate, reason: BailoutReason) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_disabled_optimization_reason(reason), kRelaxedStore);
        // Code should be the lazy compilation stub or else interpreted.
        Logger::CodeDisableOptEvent(
            Isolate::logger(isolate),
            direct_handle_AbstractCode(Self::abstract_code(this, isolate), isolate),
            direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                Tagged_SharedFunctionInfo::new_SharedFunctionInfo_ptr(this),
                isolate,
            ),
        );
        if (*v8_flags.p()).trace_opt.to_bool() {
            let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
            let _scope = rt::guard(&raw mut scope);
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c"[disabled optimization for ".as_ptr(),
                rt::va!(),
            );
            ShortPrint__IO_FILE_ptr(
                Tagged_Object::new_HeapObject_ptr(this as *const HeapObject),
                CodeTracer_Scope::file(&raw const scope),
            );
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c", reason: %s]\n".as_ptr(),
                rt::va!(GetBailoutReason(reason)),
            );
        }
    }

    // static
    pub unsafe fn InitFromFunctionLiteral_Isolate(isolate: *mut Isolate, lit: *mut FunctionLiteral, is_toplevel: bool) {
        let raw_sfi: Tagged_SharedFunctionInfo = FunctionLiteral::shared_function_info(lit).op_deref();
        // When adding fields here, make sure DeclarationScope::AnalyzePartially is
        // updated accordingly.
        Self::set_internal_formal_parameter_count(
            raw_sfi.op_arrow(),
            JSParameterCount(FunctionLiteral::parameter_count(lit)),
        );
        Self::SetFunctionTokenPosition(
            raw_sfi.op_arrow(),
            FunctionLiteral::function_token_position(lit),
            FunctionLiteral::start_position(lit),
        );
        Self::set_syntax_kind(raw_sfi.op_arrow(), FunctionLiteral::syntax_kind(lit));
        Self::set_allows_lazy_compilation(raw_sfi.op_arrow(), FunctionLiteral::AllowsLazyCompilation(lit));
        Self::set_language_mode(raw_sfi.op_arrow(), FunctionLiteral::language_mode(lit));
        Self::set_requires_instance_members_initializer(
            raw_sfi.op_arrow(),
            FunctionLiteral::requires_instance_members_initializer(lit),
        );
        Self::set_class_scope_has_private_brand(
            raw_sfi.op_arrow(),
            FunctionLiteral::class_scope_has_private_brand(lit),
        );
        Self::set_has_static_private_methods_or_accessors(
            raw_sfi.op_arrow(),
            FunctionLiteral::has_static_private_methods_or_accessors(lit),
        );
        Self::set_is_hoisted_in_context(
            raw_sfi.op_arrow(),
            Scope::is_hoisted_in_context(FunctionLiteral::scope(lit) as *const Scope),
        );
        Self::set_class_initializer_allows_await(
            raw_sfi.op_arrow(),
            DeclarationScope::class_initializer_allows_await(FunctionLiteral::scope(lit)),
        );
        Self::set_is_toplevel(raw_sfi.op_arrow(), is_toplevel);
        let outer_scope = Scope::GetOuterScopeWithContext(FunctionLiteral::scope(lit) as *mut Scope);
        if !outer_scope.is_null() {
            Self::set_outer_scope_info(
                raw_sfi.op_arrow(),
                Tagged_Union_ScopeInfo_TheHole::new_ScopeInfo(Scope::scope_info(outer_scope).op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            Self::set_private_name_lookup_skips_outer_class(
                raw_sfi.op_arrow(),
                Scope::private_name_lookup_skips_outer_class(FunctionLiteral::scope(lit) as *const Scope),
            );
        }
        if Scope::from_scope_info(FunctionLiteral::scope(lit) as *const Scope) {
            Self::SetScopeInfo(
                raw_sfi.op_arrow(),
                Scope::scope_info(FunctionLiteral::scope(lit) as *const Scope).op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_length(raw_sfi.op_arrow(), FunctionLiteral::function_length(lit) as u16);
        // For lazy parsed functions, the following flags will be inaccurate since
        // we don't have the information yet. They're set later in
        // UpdateSharedFunctionFlagsAfterCompilation (compiler.cc), when the
        // function is really parsed and compiled.
        if FunctionLiteral::ShouldEagerCompile(lit) {
            Self::set_has_duplicate_parameters(raw_sfi.op_arrow(), FunctionLiteral::has_duplicate_parameters(lit));
            Self::UpdateAndFinalizeExpectedNofPropertiesFromEstimate(raw_sfi.op_arrow(), lit);
            // If we're about to eager compile, we'll have the function literal
            // available, so there's no need to wastefully allocate an uncompiled
            // data.
            return;
        }
        Self::UpdateExpectedNofPropertiesFromEstimate(raw_sfi.op_arrow(), lit);
        Self::CreateAndSetUncompiledData_Isolate(isolate, lit);
    }

    pub unsafe fn InitFromFunctionLiteral_LocalIsolate(
        isolate: *mut LocalIsolate,
        lit: *mut FunctionLiteral,
        is_toplevel: bool,
    ) {
        let raw_sfi: Tagged_SharedFunctionInfo = FunctionLiteral::shared_function_info(lit).op_deref();
        // When adding fields here, make sure DeclarationScope::AnalyzePartially is
        // updated accordingly.
        Self::set_internal_formal_parameter_count(
            raw_sfi.op_arrow(),
            JSParameterCount(FunctionLiteral::parameter_count(lit)),
        );
        Self::SetFunctionTokenPosition(
            raw_sfi.op_arrow(),
            FunctionLiteral::function_token_position(lit),
            FunctionLiteral::start_position(lit),
        );
        Self::set_syntax_kind(raw_sfi.op_arrow(), FunctionLiteral::syntax_kind(lit));
        Self::set_allows_lazy_compilation(raw_sfi.op_arrow(), FunctionLiteral::AllowsLazyCompilation(lit));
        Self::set_language_mode(raw_sfi.op_arrow(), FunctionLiteral::language_mode(lit));
        Self::set_requires_instance_members_initializer(
            raw_sfi.op_arrow(),
            FunctionLiteral::requires_instance_members_initializer(lit),
        );
        Self::set_class_scope_has_private_brand(
            raw_sfi.op_arrow(),
            FunctionLiteral::class_scope_has_private_brand(lit),
        );
        Self::set_has_static_private_methods_or_accessors(
            raw_sfi.op_arrow(),
            FunctionLiteral::has_static_private_methods_or_accessors(lit),
        );
        Self::set_is_hoisted_in_context(
            raw_sfi.op_arrow(),
            Scope::is_hoisted_in_context(FunctionLiteral::scope(lit) as *const Scope),
        );
        Self::set_class_initializer_allows_await(
            raw_sfi.op_arrow(),
            DeclarationScope::class_initializer_allows_await(FunctionLiteral::scope(lit)),
        );
        Self::set_is_toplevel(raw_sfi.op_arrow(), is_toplevel);
        let outer_scope = Scope::GetOuterScopeWithContext(FunctionLiteral::scope(lit) as *mut Scope);
        if !outer_scope.is_null() {
            Self::set_outer_scope_info(
                raw_sfi.op_arrow(),
                Tagged_Union_ScopeInfo_TheHole::new_ScopeInfo(Scope::scope_info(outer_scope).op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            Self::set_private_name_lookup_skips_outer_class(
                raw_sfi.op_arrow(),
                Scope::private_name_lookup_skips_outer_class(FunctionLiteral::scope(lit) as *const Scope),
            );
        }
        if Scope::from_scope_info(FunctionLiteral::scope(lit) as *const Scope) {
            Self::SetScopeInfo(
                raw_sfi.op_arrow(),
                Scope::scope_info(FunctionLiteral::scope(lit) as *const Scope).op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_length(raw_sfi.op_arrow(), FunctionLiteral::function_length(lit) as u16);
        // For lazy parsed functions, the following flags will be inaccurate since
        // we don't have the information yet. They're set later in
        // UpdateSharedFunctionFlagsAfterCompilation (compiler.cc), when the
        // function is really parsed and compiled.
        if FunctionLiteral::ShouldEagerCompile(lit) {
            Self::set_has_duplicate_parameters(raw_sfi.op_arrow(), FunctionLiteral::has_duplicate_parameters(lit));
            Self::UpdateAndFinalizeExpectedNofPropertiesFromEstimate(raw_sfi.op_arrow(), lit);
            // If we're about to eager compile, we'll have the function literal
            // available, so there's no need to wastefully allocate an uncompiled
            // data.
            return;
        }
        Self::UpdateExpectedNofPropertiesFromEstimate(raw_sfi.op_arrow(), lit);
        Self::CreateAndSetUncompiledData_LocalIsolate(isolate, lit);
    }

    pub unsafe fn CreateAndSetUncompiledData_Isolate(isolate: *mut Isolate, lit: *mut FunctionLiteral) {
        let mut data = DirectHandle_UncompiledData::new();
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        if !scope_data.is_null() {
            let preparse_data: Handle_PreparseData =
                ((**(scope_data as *const *const ProducedPreparseData_vtable)).Serialize)(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                data = DirectHandle_UncompiledData::new_a7ee(
                    FactoryBase_Factory::NewUncompiledDataWithPreparseDataAndJob(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
            } else {
                data = DirectHandle_UncompiledData::new_UncompiledDataWithPreparseData(
                    FactoryBase_Factory::NewUncompiledDataWithPreparseData(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName(lit, isolate)),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            data = DirectHandle_UncompiledData::new_69fa(
                FactoryBase_Factory::NewUncompiledDataWithoutPreparseDataWithJob(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            );
        } else {
            data = DirectHandle_UncompiledData::new_6225(FactoryBase_Factory::NewUncompiledDataWithoutPreparseData(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName(lit, isolate)),
                FunctionLiteral::start_position(lit),
                FunctionLiteral::end_position(lit),
            ));
        }
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).op_arrow().op_arrow(),
            data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CreateAndSetUncompiledData_LocalIsolate(isolate: *mut LocalIsolate, lit: *mut FunctionLiteral) {
        let mut data = DirectHandle_UncompiledData::new();
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        if !scope_data.is_null() {
            let preparse_data: Handle_PreparseData =
                ((**(scope_data as *const *const ProducedPreparseData_vtable)).Serialize_2)(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                data = DirectHandle_UncompiledData::new_a7ee(
                    FactoryBase_LocalFactory::NewUncompiledDataWithPreparseDataAndJob(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                        DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName_LocalIsolate_ptr(
                            lit, isolate,
                        )),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
            } else {
                data = DirectHandle_UncompiledData::new_UncompiledDataWithPreparseData(
                    FactoryBase_LocalFactory::NewUncompiledDataWithPreparseData(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                        DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName_LocalIsolate_ptr(
                            lit, isolate,
                        )),
                        FunctionLiteral::start_position(lit),
                        FunctionLiteral::end_position(lit),
                        DirectHandle_PreparseData::new_PreparseData(preparse_data),
                    ),
                );
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            data = DirectHandle_UncompiledData::new_69fa(
                FactoryBase_LocalFactory::NewUncompiledDataWithoutPreparseDataWithJob(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ),
            );
        } else {
            data =
                DirectHandle_UncompiledData::new_6225(FactoryBase_LocalFactory::NewUncompiledDataWithoutPreparseData(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    DirectHandle_String_::new_String_(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)),
                    FunctionLiteral::start_position(lit),
                    FunctionLiteral::end_position(lit),
                ));
        }
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).op_arrow().op_arrow(),
            data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn get_property_estimate_from_literal(this: *mut Self, literal: *mut FunctionLiteral) -> u16 {
        let mut estimate = FunctionLiteral::expected_property_count(literal);
        // If this is a class constructor, we may have already parsed fields.
        if Self::is_class_constructor(this) {
            estimate = estimate.wrapping_add(Self::expected_nof_properties(this) as i32);
        }
        estimate as u16
    }

    pub unsafe fn UpdateExpectedNofPropertiesFromEstimate(this: *mut Self, literal: *mut FunctionLiteral) {
        // Limit actual estimate to fit in a 8 bit field, we will never allocate
        // more than this in any case.
        let estimate = Self::get_property_estimate_from_literal(this, literal) as i32;
        Self::set_expected_nof_properties(this, estimate.min(kMaxUInt8) as u8);
    }

    pub unsafe fn UpdateAndFinalizeExpectedNofPropertiesFromEstimate(this: *mut Self, literal: *mut FunctionLiteral) {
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
        estimate = estimate.min(kMaxUInt8);
        Self::set_expected_nof_properties(this, estimate as u8);
        Self::set_are_properties_final(this, true);
    }

    pub unsafe fn SetFunctionTokenPosition(this: *mut Self, function_token_position: i32, start_position: i32) {
        let mut offset: i32 = 0;
        if function_token_position == kNoSourcePosition {
            offset = 0;
        } else {
            offset = start_position.wrapping_sub(function_token_position);
        }
        if offset > Self::kMaximumFunctionTokenOffset {
            offset = Self::kFunctionTokenOutOfRange as i32;
        }
        Self::set_raw_function_token_offset(this, offset as u16);
    }

    pub unsafe fn StartPosition(this: *const Self) -> i32 {
        let mut info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::StartPosition(info.op_arrow());
        }
        let isolate = GetCurrentIsolateForSandbox();
        if Self::HasUncompiledData(this, isolate) {
            // Works with or without scope.
            return UncompiledData::start_position(Self::uncompiled_data(this, isolate).op_arrow());
        }
        if Self::IsApiFunction(this) {
            return 0;
        }
        if Self::HasBuiltinId(this) {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID kCompileLazy. Since the source positions are not
            // known at this point, we return kNoSourcePosition. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if Self::builtin_id(this) == builtin::CompileLazy {
                return kNoSourcePosition;
            }
            return 0;
        }
        if Self::HasWasmExportedFunctionData(this, isolate) {
            let instance_data =
                WasmExportedFunctionData::instance_data(Self::wasm_exported_function_data(this).op_arrow());
            let func_index =
                WasmExportedFunctionData::function_index(Self::wasm_exported_function_data(this).op_arrow());
            let function: *const WasmFunction = vector_WasmFunction::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(instance_data.op_arrow())).functions,
                func_index as usize,
            );
            return (*function).code.offset() as i32;
        }
        kNoSourcePosition
    }

    pub unsafe fn EndPosition(this: *const Self) -> i32 {
        let mut info = Tagged_ScopeInfo::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::EndPosition(info.op_arrow());
        }
        let isolate = GetCurrentIsolateForSandbox();
        if Self::HasUncompiledData(this, isolate) {
            // Works with or without scope.
            return UncompiledData::end_position(Self::uncompiled_data(this, isolate).op_arrow());
        }
        if Self::IsApiFunction(this) {
            return 0;
        }
        if Self::HasBuiltinId(this) {
            // A newly allocated SharedFunctionInfo without UncompiledData attached
            // holds the builtin ID kCompileLazy. Since the source positions are not
            // known at this point, we return kNoSourcePosition. This allows the heap
            // snapshot generator to safely iterate over such an SFI in this transient
            // state (e.g. when a GC is triggered during its creation).
            if Self::builtin_id(this) == builtin::CompileLazy {
                return kNoSourcePosition;
            }
            return 0;
        }
        if Self::HasWasmExportedFunctionData(this, isolate) {
            let instance_data =
                WasmExportedFunctionData::instance_data(Self::wasm_exported_function_data(this).op_arrow());
            let func_index =
                WasmExportedFunctionData::function_index(Self::wasm_exported_function_data(this).op_arrow());
            let function: *const WasmFunction = vector_WasmFunction::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(instance_data.op_arrow())).functions,
                func_index as usize,
            );
            return (*function).code.end_offset() as i32;
        }
        kNoSourcePosition
    }

    pub unsafe fn cached_tiering_decision(this: *mut Self) -> CachedTieringDecision {
        Self::flags2(this).cached_tiering_decision()
    }

    pub unsafe fn set_cached_tiering_decision(this: *mut Self, decision: CachedTieringDecision) {
        Self::set_flags2(this, Self::flags2(this).with_cached_tiering_decision(decision));
    }

    // static
    pub unsafe fn EnsureBytecodeArrayAvailable(
        isolate: *mut Isolate,
        shared_info: Handle_SharedFunctionInfo,
        is_compiled_scope: *mut IsCompiledScope,
        flag: CreateSourcePositions,
    ) {
        if !Self::HasBytecodeArray(shared_info.op_arrow().op_arrow()) {
            if !Compiler::Compile_Handle_SharedFunctionInfo(
                isolate,
                shared_info,
                Compiler::CLEAR_EXCEPTION,
                is_compiled_scope,
                flag,
            ) {
                rt::fatal!(V8_Fatal, c"Failed to compile shared info that was already compiled before");
            }
        } else {
            IsCompiledScope::op_assign(
                is_compiled_scope,
                &mut Self::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow(), isolate),
            );
        }
    }

    // static
    pub unsafe fn EnsureSourcePositionsAvailable(
        mut isolate: *mut Isolate,
        shared_info: DirectHandle_SharedFunctionInfo,
    ) {
        if Self::CanCollectSourcePosition(shared_info.op_arrow().op_arrow().op_arrow(), isolate) {
            let mut exception_scope = optional_ExceptionScope::new();
            let _exception_scope = rt::guard(&raw mut exception_scope);
            if Isolate::has_exception(isolate) {
                optional_ExceptionScope::emplace_Isolate_ptr_ref_0(&raw mut exception_scope, &raw mut isolate);
            }
            Compiler::CollectSourcePositions(isolate, shared_info);
        }
    }

    // static
    pub unsafe fn InstallDebugBytecode(shared: DirectHandle_SharedFunctionInfo, isolate: *mut Isolate) {
        let original_bytecode_array = DirectHandle_BytecodeArray::new_Tagged_BytecodeArray(
            Self::GetBytecodeArray_Isolate(shared.op_arrow().op_arrow().op_arrow(), isolate),
            isolate,
        );
        let debug_bytecode_array = Factory::CopyBytecodeArray(Isolate::factory(isolate), original_bytecode_array);
        {
            let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
            let debug_info = Self::GetDebugInfo(shared.op_arrow().op_arrow().op_arrow(), isolate);
            DebugInfo::set_original_bytecode_array(
                debug_info.op_arrow(),
                original_bytecode_array.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            DebugInfo::set_debug_bytecode_array(
                debug_info.op_arrow(),
                debug_bytecode_array.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            Self::SetActiveBytecodeArray(
                shared.op_arrow().op_arrow().op_arrow(),
                debug_bytecode_array.op_deref(),
                IsolateForSandbox::new_Isolate(isolate),
            );
        }
    }

    // static
    pub unsafe fn UninstallDebugBytecode(shared: Tagged_SharedFunctionInfo, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
        let debug_info = Self::GetDebugInfo(shared.op_arrow(), isolate);
        let original_bytecode_array = DebugInfo::OriginalBytecodeArray(debug_info.op_arrow(), isolate);
        Self::SetActiveBytecodeArray(
            shared.op_arrow(),
            original_bytecode_array,
            IsolateForSandbox::new_Isolate(isolate),
        );
        DebugInfo::clear_original_bytecode_array(debug_info.op_arrow());
        DebugInfo::clear_debug_bytecode_array(debug_info.op_arrow());
    }

    // static
    pub unsafe fn EnsureOldForTesting(sfi: Tagged_SharedFunctionInfo) { Self::set_age(sfi.op_arrow(), Self::kMaxAge); }
}

pub unsafe fn op_shl(os: *mut ostream, i: SharedFunctionInfo_Inlineability) -> *mut ostream {
    match i {
        SharedFunctionInfo::kHasNoScript => {
            op_shl_char_traits_i8_i8_ptr(os, c"has no script".as_ptr());
        }
        SharedFunctionInfo::kNeedsBinaryCoverage => {
            op_shl_char_traits_i8_i8_ptr(os, c"needs binary coverage".as_ptr());
        }
        SharedFunctionInfo::kIsBuiltin => {
            op_shl_char_traits_i8_i8_ptr(os, c"is builtin".as_ptr());
        }
        SharedFunctionInfo::kIsNotUserCode => {
            op_shl_char_traits_i8_i8_ptr(os, c"is not user code".as_ptr());
        }
        SharedFunctionInfo::kHasNoBytecode => {
            op_shl_char_traits_i8_i8_ptr(os, c"has no bytecode".as_ptr());
        }
        SharedFunctionInfo::kExceedsBytecodeLimit => {
            op_shl_char_traits_i8_i8_ptr(os, c"exceeds bytecode limit".as_ptr());
        }
        SharedFunctionInfo::kMayContainBreakPoints => {
            op_shl_char_traits_i8_i8_ptr(os, c"may contain breakpoints".as_ptr());
        }
        SharedFunctionInfo::kHasOptimizationDisabled => {
            op_shl_char_traits_i8_i8_ptr(os, c"has optimization disabled".as_ptr());
        }
        SharedFunctionInfo::kIsInlineable => {
            op_shl_char_traits_i8_i8_ptr(os, c"is inlineable (!)".as_ptr());
        }
        _ => {}
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseData {
    pub base: HeapObject,
    pub data_length_: i32,
    pub children_length_: i32,
    pub flexible_array_member_data_: [i8; 0],
}

impl PreparseData {
    #[inline]
    pub unsafe fn data_length(this: *const Self) -> i32 { (*this).data_length_ }

    #[inline]
    pub unsafe fn children_length(this: *const Self) -> i32 { (*this).children_length_ }

    #[inline]
    pub unsafe fn ChildrenOffsetInData(data_length: i32) -> i32 {
        RoundUp_i32(data_length.wrapping_mul(kByteSize), kTaggedSize as isize)
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { Self::data_and_children(this) as *mut u8 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u8 { Self::data_and_children_const(this) as *const u8 }

    #[inline]
    pub unsafe fn children(this: *mut Self) -> *mut TaggedMember_PreparseData {
        (Self::data_and_children(this) as *mut i8).offset(Self::ChildrenOffsetInData(Self::data_length(this)) as isize)
            as *mut TaggedMember_PreparseData
    }

    #[inline]
    pub unsafe fn children_const(this: *const Self) -> *const TaggedMember_PreparseData {
        (Self::data_and_children_const(this) as *const i8)
            .offset(Self::ChildrenOffsetInData(Self::data_length(this)) as isize)
            as *const TaggedMember_PreparseData
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_PreparseData() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn data_and_children_const(this: *const Self) -> *const [i8; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn data_and_children(this: *mut Self) -> *mut [i8; 0] { &raw mut (*this).flexible_array_member_data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledData {
    pub base: ExposedTrustedObject,
    pub inferred_name_: TaggedMember_String_,
    pub start_position_: i32,
    pub end_position_: i32,
}

impl UncompiledData {
    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position_ }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, value: i32) { (*this).start_position_ = value; }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_ }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, value: i32) { (*this).end_position_ = value; }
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
    pub preparse_data_: TaggedMember_PreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataWithJob {
    pub base: UncompiledDataWithoutPreparseData,
    pub job__bytes: [u8; 8],
}

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline(always)]
    pub unsafe fn job_(&self) -> *mut usize { (&raw const *self as *mut u8).add(20) as *mut usize }
}

impl UncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn job(this: *const Self) -> usize { (*this).job_().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(this: *mut Self, value: usize) { (*this).job_().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataAndJob {
    pub base: UncompiledDataWithPreparseData,
    pub job__bytes: [u8; 8],
}

impl UncompiledDataWithPreparseDataAndJob {
    #[inline(always)]
    pub unsafe fn job_(&self) -> *mut usize { (&raw const *self as *mut u8).add(24) as *mut usize }
}

impl UncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn job(this: *const Self) -> usize { (*this).job_().read_unaligned() }

    #[inline]
    pub unsafe fn set_job(this: *mut Self, value: usize) { (*this).job_().write_unaligned(value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterData {
    pub base: ExposedTrustedObject,
    pub bytecode_array_: TaggedMember_BytecodeArray_baf2,
    pub interpreter_trampoline_: TaggedMember_Code_144a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo {
    pub base: HeapObject,
    pub trusted_function_data_: TrustedPointerMember_ExposedTrustedObject_8_13,
    // Set the function data to the "illegal" builtin by default. Ideally we'd use
    // some sort of "uninitialized" marker here, but it's cheaper to use a valid
    // builtin and avoid having to do uninitialized checks elsewhere.
    pub untrusted_function_data_: TaggedMember_Object,
    // Set the name to the no-name sentinel, this can be updated later.
    pub name_or_scope_info_: TaggedMember_Union_Smi_String__ScopeInfo,
    pub outer_scope_info_or_feedback_metadata_: TaggedMember_92bb,
    pub script_: TaggedMember_HeapObject,
    pub length_: u16,
    pub formal_parameter_count_: u16,
    pub function_token_offset_: u16,
    pub expected_nof_properties_: u8,
    pub flags2_: SharedFunctionInfo_Flags2,
    // All flags default to false or 0, except ConstructAsBuiltinBit just because
    // we're using the kIllegal builtin.
    pub flags_: __Cr_atomic_Flags_fcb00,
    pub function_literal_id_: atomic_i32,
    pub unique_id_: i32,
    pub age_: atomic_u16,
    pub feedback_slot_: atomic_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_22407,
}

impl SharedFunctionInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_22407::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_22407::new() } }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind { self.base.get_BitField_FunctionKind_0_5() }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base.with_BitField_FunctionKind_0_5(value)
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool { self.base.get_BitField_bool_6_1() }

    #[inline]
    pub unsafe fn with_is_strict(self, value: bool) -> Self { self.base.with_BitField_bool_6_1(value) }

    #[inline]
    pub unsafe fn is_class_constructor(self) -> bool { self.base.get_BitField_bool_10_1() }

    #[inline]
    pub unsafe fn with_is_class_constructor(self, value: bool) -> Self { self.base.with_BitField_bool_10_1(value) }

    #[inline]
    pub unsafe fn function_map_index(self) -> u32 { self.base.get_BitField_u32_13_5() }

    #[inline]
    pub unsafe fn with_function_map_index(self, value: u32) -> Self { self.base.with_BitField_u32_13_5(value) }

    #[inline]
    pub unsafe fn disabled_optimization_reason(self) -> BailoutReason { self.base.get_BitField_BailoutReason_18_4() }

    #[inline]
    pub unsafe fn with_disabled_optimization_reason(self, value: BailoutReason) -> Self {
        self.base.with_BitField_BailoutReason_18_4(value)
    }

    #[inline]
    pub unsafe fn construct_as_builtin(self) -> bool { self.base.get_BitField_bool_23_1() }

    #[inline]
    pub unsafe fn with_construct_as_builtin(self, value: bool) -> Self { self.base.with_BitField_bool_23_1(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Flags2 {
    pub base: BitFieldGroup_Flags2_u8,
}

impl SharedFunctionInfo_Flags2 {
    #[inline]
    pub unsafe fn new_u8(p1: u8) -> Self { Self { base: BitFieldGroup_Flags2_u8::new_u8(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_Flags2_u8::new() } }

    #[inline]
    pub unsafe fn cached_tiering_decision(self) -> CachedTieringDecision { self.base.get_3f28() }

    #[inline]
    pub unsafe fn with_cached_tiering_decision(self, value: CachedTieringDecision) -> Self {
        self.base.with_b4f0(value)
    }
}

impl SharedFunctionInfo {
    pub const kNoSharedNameSentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };

    pub const kMaxAge: u16 = 65535;

    pub const kTrustedDataTrustedPointerRange: TrustedPointerTagRange = kSFITrustedDataTrustedPointerRange;
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_BytecodeArrays {
    pub original_bytes: [u8; 8],
    pub active_bytes: [u8; 8],
}

impl SharedFunctionInfo_BytecodeArrays {
    #[inline(always)]
    pub unsafe fn original(&self) -> *mut Tagged_BytecodeArray { &raw const *self as *mut Tagged_BytecodeArray }

    #[inline(always)]
    pub unsafe fn active(&self) -> *mut Tagged_BytecodeArray {
        (&raw const *self as *mut u8).add(8) as *mut Tagged_BytecodeArray
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Lambda {
    pub _empty: u8,
}

pub type SharedFunctionInfo_Inlineability = u32;
impl SharedFunctionInfo {
    pub const kHasNoScript: SharedFunctionInfo_Inlineability = 0;
    pub const kNeedsBinaryCoverage: SharedFunctionInfo_Inlineability = 1;
    pub const kIsBuiltin: SharedFunctionInfo_Inlineability = 2;
    pub const kIsNotUserCode: SharedFunctionInfo_Inlineability = 3;
    pub const kHasNoBytecode: SharedFunctionInfo_Inlineability = 4;
    pub const kExceedsBytecodeLimit: SharedFunctionInfo_Inlineability = 5;
    pub const kMayContainBreakPoints: SharedFunctionInfo_Inlineability = 6;
    pub const kHasOptimizationDisabled: SharedFunctionInfo_Inlineability = 7;
    pub const kIsInlineable: SharedFunctionInfo_Inlineability = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_ScriptIterator {
    pub infos_: Handle_WeakFixedArray,
    pub index_: u32,
}

impl SharedFunctionInfo {
    // Constants.
    pub const kMaximumFunctionTokenOffset: i32 = kMaxUInt16 - 1;

    pub const kFunctionTokenOutOfRange: u16 = 65535;

    pub const kEndOfStrongFieldsOffset: i32 = (offset_of!(Self, script_) + kTaggedSize as usize) as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoWrapper {
    pub base: TrustedObject,
    pub shared_info_: TaggedMember_SharedFunctionInfo,
}

impl SharedFunctionInfoWrapper {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

// Printing support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceCodeOf {
    pub value: Tagged_SharedFunctionInfo,
    pub max_length: i32,
}

impl SourceCodeOf {
    #[inline]
    pub unsafe fn new(v: Tagged_SharedFunctionInfo, max: i32) -> Self { Self { value: v, max_length: max } }
}

// IsCompiledScope enables a caller to check if a function is compiled, and
// ensure it remains compiled (i.e., doesn't have it's bytecode flushed) while
// the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCompiledScope {
    pub retain_code_: MaybeHandle_HeapObject,
    pub is_compiled_: bool,
}

impl IsCompiledScope {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).retain_code_ = (*p1).retain_code_;
        (*this).is_compiled_ = (*p1).is_compiled_;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { retain_code_: MaybeHandle_HeapObject::new(), is_compiled_: false } }

    #[inline]
    pub unsafe fn is_compiled(self) -> bool { self.is_compiled_ }
}

// IsBaselineCompiledScope enables a caller to check if a function is baseline
// compiled, and ensure it remains compiled (i.e., doesn't have it's baseline
// code flushed) while the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBaselineCompiledScope {
    pub retain_code_: MaybeHandle_Code,
    pub is_compiled_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapBasicBlockProfilerData {
    pub base: HeapObject,
    pub block_ids_: TaggedMember_ByteArray,
    pub counts_: TaggedMember_ByteArray,
    pub branches_: TaggedMember_ByteArray,
    pub name_: TaggedMember_String_,
    pub schedule_: TaggedMember_String_,
    pub code_: TaggedMember_String_,
    pub hash_: TaggedMember_Smi,
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/shared-function-info-inl.h, src/objects/shared-function-info.cc, src/objects/shared-function-info.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::TagRange;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_Flags_0_f7ff6, __Cr_atomic_d82f7, __atomic_base_i32_0, __atomic_base_u16_0, atomic_i32,
    atomic_u16,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_ExceptionScope_0, optional_Tagged_DebugInfo,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{
    AllowAllocationTag, ClearRecordedSlotsTag, CreateSourcePositionsTag, HeapObjectSizeTag,
    InvalidateExternalPointerSlotsTag, InvalidateRecordedSlotsTag,
};
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::bit_field::{
    BitField_BailoutReason_18_4, BitField_FunctionKind_0_5, BitField_FunctionSyntaxKind_7_3, BitField_bool_0_1_u8,
    BitField_bool_10_1, BitField_bool_11_1, BitField_bool_12_1, BitField_bool_1_1_u8, BitField_bool_22_1,
    BitField_bool_23_1, BitField_bool_24_1, BitField_bool_25_1, BitField_bool_26_1, BitField_bool_27_1,
    BitField_bool_28_1, BitField_bool_29_1, BitField_bool_2_1_u8, BitField_bool_30_1, BitField_bool_3_1_u8,
    BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1_u8, BitField_u32_13_5, base_kShift_0b8df,
    base_kShift_185f4, base_kShift_1b599, base_kShift_26d4c, base_kShift_28f21, base_kShift_39a91, base_kShift_41d33,
    base_kShift_445f6, base_kShift_46c08, base_kShift_59609, base_kShift_5b854, base_kShift_65137, base_kShift_6949d,
    base_kShift_a1b38, base_kShift_aba77, base_kShift_ac8b2, base_kShift_c1c55, base_kShift_caed2, base_kShift_e82a8,
    base_kShift_ef6c2, base_kShift_f0bc7,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{
    BailoutReason, GetBailoutReason, IsTerminalBailoutReason, IsTerminalBailoutReasonForMaglev,
    IsTerminalBailoutReasonForTurbofan,
};
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, CachedTieringDecision, JSParameterCount, LanguageMode, RelaxedLoadTag, RelaxedStoreTag,
    ReleaseStoreTag, allocation_type, construct_language_mode, is_sloppy, is_strict, kAcquireLoad, kByteSize,
    kDontAdaptArgumentsSentinel, kDontThrow, kFunctionLiteralIdTopLevel, kInvalidInfoId, kJSArgcReceiverSlots,
    kMaxUInt16, kMaxUInt8, kNoSourcePosition, kRelaxedLoad, kRelaxedStore, kReleaseStore, kTaggedSize,
};
use crate::src::copies::base::hashing::hash_combine_i32_i32;
use crate::src::copies::base::logging::CmpEQImpl_CodeKind_CodeKind;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope};
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, indirect_handle_Isolate_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::code_events::Logger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Is_UncompiledData_TrustedObject, SbxCast_InterpreterData_ba02, SbxCast_f1e5, TryCast_BytecodeArray_732f,
    TryCast_BytecodeArray_b73f, TryCast_Code_TrustedObject_Tagged, TryCast_InterpreterData_3adc,
    TryCast_InterpreterData_8c70, TryCast_ScopeInfo_1f02, TryCast_ScopeInfo_651f, TryCast_Tagged_Code_ptr,
    TryCast_TrustedObject_f079, TryCast_f874, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_9973d,
    internal_Cast_T_SourceLocation_520_aa431, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_44d53, internal_TrustedCast_T_SourceLocation_390_8b37f,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f, internal_UncheckedCast_T_244_1b01b,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray,
    kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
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
use crate::src::objects::hole::TheHole;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_ScopeInfo_TheHole,
    Tagged_Union_Smi_String_, Tagged_Union_Smi_TrustedObject, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_92bb, TaggedMember_ByteArray, TaggedMember_BytecodeArray_baf2, TaggedMember_Code_144a,
    TaggedMember_HeapObject, TaggedMember_Object, TaggedMember_PreparseData, TaggedMember_SharedFunctionInfo,
    TaggedMember_Smi, TaggedMember_String_, TaggedMember_Union_Smi_String__ScopeInfo,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{
    Union_BytecodeArray_0e2d, Union_ScopeInfo_5fcd, Union_Smi_String__ScopeInfo, internal_Union_e13b5,
};
use crate::src::parsing::preparse_data::ProducedPreparseData_vtable;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::trusted_pointer::{TrustedPointerField, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::{
    kSFITrustedDataTrustedPointerRange, kUncompiledDataTrustedPointerTag, kWasmCapiFunctionDataTrustedPointerTag,
};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::{PassesFilter, PrintF__IO_FILE_ptr};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmExportedFunction, WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction,
    WasmResumeData, WasmTrustedInstanceData, on_resume,
};
use rt::offset_of;

impl PreparseData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, data_length: i32, children_length: i32) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).preparse_data_map());
        (*this).data_length_ = data_length;
        (*this).children_length_ = children_length;
        MemsetTagged_T::<CompressedObjectSlot>(
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(Self::children(this) as *const TaggedImpl<0, u32>).base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Null>(AllocationWitness::roots(witness).null_value()),
            children_length as usize,
        );
        Self::clear_padding(this);
    }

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

    /// Clear uninitialized padding space.
    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        let data_end_offset = Self::data_length(this).wrapping_mul(size_of::<u8>() as i32);
        let padding_size = Self::ChildrenOffsetInData(Self::data_length(this)).wrapping_sub(data_end_offset);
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
    pub unsafe fn get_child(this: *const Self, index: i32) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        TaggedMember_PreparseData::internal_Relaxed_Load_const_4fbeb(Self::children_const(this).offset(index as isize))
    }

    #[inline]
    pub unsafe fn set_child(
        this: *mut Self,
        index: i32,
        value: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_PreparseData::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_c13ad(
            Self::children(this).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).inferred_name_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_inferred_name(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).inferred_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn preparse_data(this: *const Self) -> internal_Tagged_c3d49<PreparseData, Tagged_HeapObject> {
        (*this).preparse_data_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_preparse_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<PreparseData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_PreparseData::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).preparse_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl InterpreterData {
    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        (*this).bytecode_array_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_bytecode_array(
        this: *mut Self,
        value: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_BytecodeArray_baf2::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).bytecode_array_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interpreter_trampoline(this: *const Self) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        (*this).interpreter_trampoline_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_interpreter_trampoline(
        this: *mut Self,
        value: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Code_144a::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).interpreter_trampoline_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl SharedFunctionInfo {
    /// [name_or_scope_info]: Function name string, kNoSharedNameSentinel or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn name_or_scope_info(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_351e1<Union_Smi_String__ScopeInfo, Tagged_Object> {
        TaggedMember_Union_Smi_String__ScopeInfo::internal_Acquire_Load_const_749db(
            &raw const (*this).name_or_scope_info_,
        )
    }

    /// [name_or_scope_info]: Function name string, kNoSharedNameSentinel or
    /// ScopeInfo.
    #[inline]
    pub unsafe fn set_name_or_scope_info(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_String__ScopeInfo, Tagged_Object>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_String__ScopeInfo::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
            &raw mut (*this).name_or_scope_info_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn script_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_HeapObject {
        TaggedMember_HeapObject::internal_Acquire_Load_const_a54b7(&raw const (*this).script_)
    }

    /// [script]: the Script from which the function originates, or undefined.
    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged_HeapObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::Release_Store_Tagged_HeapObject(
            &raw mut (*this).script_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Use `raw_script` if deserialization of this SharedFunctionInfo may still
    /// be in progress and thus the `script` field still equal to
    /// Smi::uninitialized_deserialization_value.
    #[inline]
    pub unsafe fn raw_script(this: *const Self, p1: AcquireLoadTag) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_HeapObject::internal_Acquire_Load_const_a54b7(&raw const (*this).script_).base,
        )
    }

    /// For the sandbox, the function's data is split across two fields, with the
    /// "trusted" part containing a trusted pointer and the regular/untrusted part
    /// containing a tagged pointer. In that case, code accessing the data field
    /// will first load the trusted data field. If that is empty (i.e.
    /// kNullTrustedPointerHandle), it will then load the regular field. With
    /// that, the only racy transition would be a tagged -> trusted transition
    /// (one thread may first read the empty trusted pointer, then another thread
    /// transitions to the trusted field, clearing the tagged field, and then the
    /// first thread continues to load the tagged field). As such, this transition
    /// is only allowed on the main thread. From a GC perspective, both fields
    /// always contain a valid value and so can be processed unconditionally.
    /// Only one of these two fields should be in use at any time and the other
    /// field should be cleared. As such, when setting these fields use
    /// SetTrustedData() and SetUntrustedData() which automatically clear the
    /// inactive field.
    /// TODO(chromium:1490564): try to merge these two fields back together, for
    /// example by moving all data objects into trusted space.
    #[inline]
    pub unsafe fn SetTrustedData(
        this: *mut Self,
        value: internal_Tagged_c3d49<ExposedTrustedObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<ExposedTrustedObject>::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_c3407::<
            8,
            13,
        >(&raw mut (*this).trusted_function_data_, this as *mut HeapObject, value, mode);
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the untrusted data field. Using -1 here as cleared data
        // value allows HasBuiltinId to become quite simple, as it can just check if
        // the untrusted data is a Smi containing a valid builtin ID.
        let kClearedUntrustedFunctionDataValue: i32 = -1;
        TaggedMember_Object::Release_Store_Tagged_Object(
            &raw mut (*this).untrusted_function_data_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(kClearedUntrustedFunctionDataValue).base),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn SetUntrustedData(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::Release_Store_Tagged_Object(
            &raw mut (*this).untrusted_function_data_,
            this as *mut HeapObject,
            value,
            mode,
        );
        // Only one of trusted_function_data and untrusted_function_data can be in
        // use, so clear the trusted data field.
        TrustedPointerMember::<ExposedTrustedObject>::clear(
            &raw mut (*this).trusted_function_data_,
            this as *mut HeapObject,
        );
    }

    #[inline]
    pub unsafe fn HasTrustedData(this: *const Self) -> bool {
        !TrustedPointerMember::<ExposedTrustedObject>::is_empty(&raw const (*this).trusted_function_data_)
    }

    /// Some code may encounter unreachable unusable objects and needs to skip
    /// over them without crashing.
    /// If we end up needing to check for this condition in many places, it might
    /// be easier to instead clear the trusted pointer of these SFIs as they are
    /// anyway unusable (and should always be unreachable as well).
    #[inline]
    pub unsafe fn HasUnpublishedTrustedData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        TrustedPointerMember::<ExposedTrustedObject>::is_unpublished(&raw const (*this).trusted_function_data_, isolate)
    }

    /// Helper function for use when a specific data type is expected.
    #[inline]
    pub unsafe fn internal_GetTrustedData_IsolateForSandbox_const_219_a25f1<T: Copy, const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<T, T>(
            TrustedPointerField::internal_ReadTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_9e837::<
                T,
                N,
            >(
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
                offset_of!(Self, trusted_function_data_),
                isolate,
                kAcquireLoad,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_GetTrustedData_IsolateForSandbox_const_219_4f84b<T: Copy, const N: u16>(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<T, T>(
            TrustedPointerField::internal_ReadTrustedPointerField_Tagged_HeapObject_usize_IsolateForSandbox_Acqui_ad783::<
                T,
                N,
            >(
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
    ) -> internal_Tagged_c3d49<WasmFunctionData, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<WasmFunctionData, WasmFunctionData>(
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
        TaggedMember_Object::internal_Acquire_Load_const_917a3(&raw const (*this).untrusted_function_data_)
    }

    /// TODO(jgruber): Remove these overloads and pass the kAcquireLoad tag
    /// explicitly.
    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged_HeapObject { Self::script_AcquireLoadTag(this, kAcquireLoad) }

    #[inline]
    pub unsafe fn has_script(this: *const Self, tag: AcquireLoadTag) -> bool {
        IsScript_Tagged_HeapObject(Self::script_AcquireLoadTag(this, tag))
    }

    #[inline]
    pub unsafe fn outer_scope_info_or_feedback_metadata(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject> {
        (*this).outer_scope_info_or_feedback_metadata_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_92bb::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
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
    ) -> internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject> {
        Self::outer_scope_info_or_feedback_metadata(this)
    }

    /// [outer scope info | feedback metadata] Shared storage for outer scope info
    /// (on uncompiled functions) and feedback metadata (on compiled functions).
    #[inline]
    pub unsafe fn set_raw_outer_scope_info_or_feedback_metadata(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set_outer_scope_info_or_feedback_metadata(this, value, mode);
    }

    #[inline]
    pub unsafe fn raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject> {
        TaggedMember_92bb::internal_Acquire_Load_const_f16c1(&raw const (*this).outer_scope_info_or_feedback_metadata_)
    }

    /// Primitive header accessors.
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
        __atomic_base_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).feedback_slot_.base.base,
            memory_order_relaxed,
        )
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
        let mut info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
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
    /// start position. Can return kFunctionTokenOutOfRange if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn raw_function_token_offset(this: *const Self) -> u16 { Self::function_token_offset(this) }

    /// The offset of the 'function' token in the script source relative to the
    /// start position. Can return kFunctionTokenOutOfRange if offset doesn't
    /// fit in 16 bits.
    #[inline]
    pub unsafe fn set_raw_function_token_offset(this: *mut Self, value: u16) {
        Self::set_function_token_offset(this, value);
    }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> SharedFunctionInfo_Flags {
        __Cr___atomic_base_Flags_0_f7ff6::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        )
    }

    /// [flags] Bit field containing various flags about the function.
    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SharedFunctionInfo_Flags, p2: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_f7ff6::store(&raw mut (*this).flags_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).function_literal_id_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, value: i32, p2: RelaxedStoreTag) {
        __atomic_base_i32_0::store(&raw mut (*this).function_literal_id_.base.base, value, memory_order_relaxed);
    }

    /// For ease of use of the BITFIELD macro.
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

    /// Returns true if the function has shared name.
    #[inline]
    pub unsafe fn HasSharedName(this: *const Self) -> bool {
        let value = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(value) {
            return ScopeInfo::HasSharedFunctionName(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        value.base.op_ne::<1>(Self::kNoSharedNameSentinel.base)
    }

    /// [name]: Returns shared name if it exists or an empty string otherwise.
    #[inline]
    pub unsafe fn Name(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        if !Self::HasSharedName(this) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                GetReadOnlyRoots().empty_string(),
            );
        }
        let value = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(value) {
            if ScopeInfo::HasFunctionName(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                return internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, String_>, String_>(
                    ScopeInfo::FunctionName(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                            value,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                GetReadOnlyRoots().empty_string(),
            );
        }
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn SetName(this: *mut Self, name: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            ScopeInfo::SetFunctionName(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                    maybe_scope_info,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                Tagged_Union_Smi_String_::internal_new_T_674_97d97::<String_>(name),
            );
        } else {
            Self::set_name_or_scope_info(
                this,
                internal_Tagged_351e1::<Union_Smi_String__ScopeInfo, Tagged_Object>::internal_new_T_674_97d97::<String_>(
                    name,
                ),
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

    /// Get the abstract code associated with the function, which will either be
    /// a Code object or a BytecodeArray.
    #[inline]
    pub unsafe fn abstract_code(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject> {
        // TODO(v8:11429): Decide if this return bytecode or baseline code, when the
        // latter is present.
        if Self::HasBytecodeArray(this) {
            internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                Self::GetBytecodeArray_Isolate(this, isolate),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                Self::GetCode(this, isolate),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    /// The position of the 'function' token in the script source. Can return
    /// kNoSourcePosition if raw_function_token_offset() returns
    /// kFunctionTokenOutOfRange.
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

    /// Returns the first value that applies (see enum definition for the order).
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
            rt::local!(mutex_guard, MutexGuardIfOffThread_LocalIsolate);
            MutexGuardIfOffThread_LocalIsolate::ctor(
                mutex_guard,
                LocalIsolate::shared_function_info_access(isolate),
                isolate,
            );
            let _mutex_guard = rt::guard(mutex_guard);
            if Self::HasBreakInfo(this, LocalIsolate::GetMainThreadIsolateUnsafe(isolate)) {
                return Self::kMayContainBreakPoints;
            }
        }
        if Self::optimization_disabled(this, code_kind) {
            return Self::kHasOptimizationDisabled;
        }
        Self::kIsInlineable
    }

    /// True if the outer class scope contains a private brand for
    /// private instance methods.
    #[inline]
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        Self::flags2(this).base.internal_get_const_64_cda1d::<0, { BitField_bool_0_1_u8::base_kMask_b9260 }>()
    }

    #[inline]
    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.internal_with_bool_const_70_ce303::<0, { BitField_bool_0_1_u8::base_kMask_b9260 }, { base_kShift_185f4 }>(value));
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(this: *const Self) -> bool {
        Self::flags2(this).base.internal_get_const_64_cda1d::<1, { BitField_bool_1_1_u8::base_kMask_66d35 }>()
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.internal_with_bool_const_70_ce303::<1, { BitField_bool_1_1_u8::base_kMask_66d35 }, { base_kShift_41d33 }>(value));
    }

    #[inline]
    pub unsafe fn is_sparkplug_compiling(this: *const Self) -> bool {
        Self::flags2(this).base.internal_get_const_64_cda1d::<2, { BitField_bool_2_1_u8::base_kMask_4746c }>()
    }

    #[inline]
    pub unsafe fn set_is_sparkplug_compiling(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.internal_with_bool_const_70_ce303::<2, { BitField_bool_2_1_u8::base_kMask_4746c }, { base_kShift_e82a8 }>(value));
    }

    #[inline]
    pub unsafe fn maglev_compilation_failed(this: *const Self) -> bool {
        Self::flags2(this).base.internal_get_const_64_cda1d::<3, { BitField_bool_3_1_u8::base_kMask_3f4ff }>()
    }

    #[inline]
    pub unsafe fn set_maglev_compilation_failed(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.internal_with_bool_const_70_ce303::<3, { BitField_bool_3_1_u8::base_kMask_3f4ff }, { base_kShift_26d4c }>(value));
    }

    #[inline]
    pub unsafe fn function_context_independent_compiled(this: *const Self) -> bool {
        Self::flags2(this).base.internal_get_const_64_cda1d::<7, { BitField_bool_7_1_u8::base_kMask_96ccf }>()
    }

    #[inline]
    pub unsafe fn set_function_context_independent_compiled(this: *mut Self, value: bool) {
        Self::set_flags2(this, Self::flags2(this).base.internal_with_bool_const_70_ce303::<7, { BitField_bool_7_1_u8::base_kMask_96ccf }, { base_kShift_0b8df }>(value));
    }

    /// How the function appears in source text.
    #[inline]
    pub unsafe fn set_syntax_kind(this: *mut Self, value: FunctionSyntaxKind) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_T_const_70_87755::<7, 3, { BitField_FunctionSyntaxKind_7_3::base_kMask_c13f7 }, { base_kShift_0b8df }>(value));
    }

    #[inline]
    pub unsafe fn syntax_kind(this: *const Self) -> FunctionSyntaxKind {
        Self::relaxed_flags(this).base.internal_get_const_64_83407::<7, 3, { BitField_FunctionSyntaxKind_7_3::base_kMask_c13f7 }, { base_kShift_0b8df }>()
    }

    /// Indicates if this function can be lazy compiled.
    #[inline]
    pub unsafe fn allows_lazy_compilation(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<12, { BitField_bool_12_1::base_kMask_30aef }>()
    }

    #[inline]
    pub unsafe fn set_allows_lazy_compilation(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<12, { BitField_bool_12_1::base_kMask_30aef }, { base_kShift_46c08 }>(value));
    }

    /// True if the function has any duplicated parameter names.
    #[inline]
    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<11, { BitField_bool_11_1::base_kMask_6d536 }>()
    }

    #[inline]
    pub unsafe fn set_has_duplicate_parameters(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<11, { BitField_bool_11_1::base_kMask_6d536 }, { base_kShift_59609 }>(value));
    }

    /// Indicates whether the function is a native function.
    /// These needs special treatment in .call and .apply since
    /// null passed as the receiver should not be translated to the
    /// global object.
    #[inline]
    pub unsafe fn native(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_1b288 }>()
    }

    #[inline]
    pub unsafe fn set_native(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(
            this,
            Self::relaxed_flags(this)
                .base
                .internal_with_bool_const_70_691bb::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                    value,
                ),
        );
    }

    /// This class constructor needs to call out to an instance fields
    /// initializer. This flag is set when creating the
    /// SharedFunctionInfo as a reminder to emit the initializer call
    /// when generating code later.
    #[inline]
    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<22, { BitField_bool_22_1::base_kMask_ff123 }>()
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<22, { BitField_bool_22_1::base_kMask_ff123 }, { base_kShift_a1b38 }>(value));
    }

    /// Indicates that the function was created by the Function function.
    /// Though it's anonymous, toString should treat it as if it had the name
    /// "anonymous".  We don't set the name itself so that the system does not
    /// see a binding for it.
    #[inline]
    pub unsafe fn name_should_print_as_anonymous(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<24, { BitField_bool_24_1::base_kMask_19afd }>()
    }

    #[inline]
    pub unsafe fn set_name_should_print_as_anonymous(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<24, { BitField_bool_24_1::base_kMask_19afd }, { base_kShift_caed2 }>(value));
    }

    /// Indicates that the function has been reported for binary code coverage.
    #[inline]
    pub unsafe fn has_reported_binary_coverage(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<25, { BitField_bool_25_1::base_kMask_c768b }>()
    }

    #[inline]
    pub unsafe fn set_has_reported_binary_coverage(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<25, { BitField_bool_25_1::base_kMask_c768b }, { base_kShift_65137 }>(value));
    }

    /// Is this function a top-level function (scripts, evals).
    #[inline]
    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<26, { BitField_bool_26_1::base_kMask_f0dde }>()
    }

    #[inline]
    pub unsafe fn set_is_toplevel(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<26, { BitField_bool_26_1::base_kMask_f0dde }, { base_kShift_39a91 }>(value));
    }

    /// [properties_are_final]: This bit is used to track if we have finished
    /// parsing its properties. The properties final bit is only used by
    /// class constructors to handle lazily parsed properties.
    #[inline]
    pub unsafe fn properties_are_final(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<27, { BitField_bool_27_1::base_kMask_d522e }>()
    }

    #[inline]
    pub unsafe fn set_properties_are_final(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<27, { BitField_bool_27_1::base_kMask_d522e }, { base_kShift_5b854 }>(value));
    }

    /// Indicates that the private name lookups inside the function skips the
    /// closest outer class scope.
    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<28, { BitField_bool_28_1::base_kMask_687a3 }>()
    }

    #[inline]
    pub unsafe fn set_private_name_lookup_skips_outer_class(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<28, { BitField_bool_28_1::base_kMask_687a3 }, { base_kShift_c1c55 }>(value));
    }

    /// Indicates that the function is a hoisted-in-context declaration.
    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<29, { BitField_bool_29_1::base_kMask_1d1c1 }>()
    }

    #[inline]
    pub unsafe fn set_is_hoisted_in_context(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<29, { BitField_bool_29_1::base_kMask_1d1c1 }, { base_kShift_445f6 }>(value));
    }

    /// Indicates that a class initializer's enclosing scope allowed await.
    #[inline]
    pub unsafe fn class_initializer_allows_await(this: *const Self) -> bool {
        Self::relaxed_flags(this).base.internal_get_const_64_fa84f::<30, { BitField_bool_30_1::base_kMask_4f662 }>()
    }

    #[inline]
    pub unsafe fn set_class_initializer_allows_await(this: *mut Self, value: bool) {
        Self::set_relaxed_flags(this, Self::relaxed_flags(this).base.internal_with_bool_const_70_691bb::<30, { BitField_bool_30_1::base_kMask_4f662 }, { base_kShift_ef6c2 }>(value));
    }

    /// Indicates whether optimizations have been disabled for this shared function
    /// info. If we cannot optimize the function we disable optimization to avoid
    /// spending time attempting to optimize it again.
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

    /// The reason why optimization was disabled.
    #[inline]
    pub unsafe fn disabled_optimization_reason(this: *const Self) -> BailoutReason {
        Self::flags(this, kRelaxedLoad).disabled_optimization_reason()
    }

    /// Indicates the language mode.
    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        construct_language_mode(Self::flags(this, kRelaxedLoad).is_strict())
    }

    #[inline]
    pub unsafe fn set_language_mode(this: *mut Self, language_mode: LanguageMode) {
        // We only allow language mode transitions that set the same language mode
        // again or go up in the chain:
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

    /// Indicates whether the source is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(this: *const Self) -> bool { Self::syntax_kind(this) == function_syntax_kind::kWrapped }

    #[inline]
    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        Self::flags(this, kRelaxedLoad).construct_as_builtin()
    }

    /// Determines and sets the ConstructAsBuiltinBit in |flags|, based on the
    /// |function_data|. Must be called when creating the SFI after other fields
    /// are initialized. The ConstructAsBuiltinBit determines whether
    /// JSBuiltinsConstructStub or JSConstructStubGeneric should be called to
    /// construct this function.
    #[inline]
    pub unsafe fn CalculateConstructAsBuiltin(this: *mut Self) {
        let mut uses_builtins_construct_stub = false;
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
        __atomic_base_u16_0::__Cr_load_memory_order_const_a0a8f(&raw const (*this).age_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_age(this: *mut Self, value: u16) {
        __atomic_base_u16_0::store(&raw mut (*this).age_.base.base, value, memory_order_relaxed);
    }

    /// Replaces the current age with a new value if the current value matches the
    /// one expected. Returns the value before this operation.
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

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        // Note: Must be kept in sync with the FastNewClosure builtin.
        let index =
            Context::FIRST_FUNCTION_MAP_INDEX.wrapping_add(Self::flags(this, kRelaxedLoad).function_map_index() as i32);
        index
    }

    /// Defines the index in a native context of closure's map instantiated using
    /// this shared function info.
    #[inline]
    pub unsafe fn set_function_map_index(this: *mut Self, mut index: i32) {
        index = index.wrapping_sub(Context::FIRST_FUNCTION_MAP_INDEX);
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_function_map_index(index as u32), kRelaxedStore);
    }

    /// Recalculates the |map_index| value after modifications of this shared info.
    #[inline]
    pub unsafe fn UpdateFunctionMapIndex(this: *mut Self) {
        let map_index = Context::FunctionMapIndex(Self::kind(this), Self::HasSharedName(this));
        Self::set_function_map_index(this, map_index);
    }

    /// Set the formal parameter count so the function code will be
    /// called without using argument adaptor frames.
    #[inline]
    pub unsafe fn DontAdaptArguments(this: *mut Self) {
        // TODO(leszeks): Revise this DCHECK now that the code field is gone.
        if Self::HasBuiltinId(this) {
            let builtin = Self::builtin_id(this);
            if Builtins::KindOf(builtin) == Builtins::TFJ {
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
    pub unsafe fn scope_info_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        let maybe_scope_info = Self::name_or_scope_info(this, tag).base;
        if IsScopeInfo(maybe_scope_info) {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                maybe_scope_info,
                SourceLocation::CurrentIfDebug(),
            );
        }
        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
            GetReadOnlyRoots().empty_scope_info(),
        )
    }

    /// Deprecated, use the ACQUIRE version instead.
    #[inline]
    pub unsafe fn scope_info(this: *const Self) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        Self::scope_info_AcquireLoadTag(this, kAcquireLoad)
    }

    #[inline]
    pub unsafe fn SetScopeInfo(
        this: *mut Self,
        scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // Move the existing name onto the ScopeInfo.
        let name_or_scope_info = Self::name_or_scope_info(this, kAcquireLoad);
        let name: Tagged_Union_Smi_String_ = if IsScopeInfo(name_or_scope_info.base) {
            ScopeInfo::FunctionName(
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_String__ScopeInfo, ScopeInfo>(
                    name_or_scope_info,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        } else {
            internal_Cast_T_SourceLocation_520_9973d::<Union_Smi_String__ScopeInfo, internal_Union_e13b5<Smi, String_>>(
                name_or_scope_info,
                SourceLocation::CurrentIfDebug(),
            )
        };
        // ScopeInfo can get promoted to read-only space. Now that we reuse them after
        // flushing bytecode, we'll actually reinstall read-only scopeinfos on
        // SharedFunctionInfos if they required a context. The read-only scopeinfos
        // should already be fully initialized though, and hence will already have the
        // right FunctionName (and InferredName if relevant).
        if ScopeInfo::FunctionName(scope_info.op_arrow()).base.base.op_ne::<1>(name.base.base) {
            ScopeInfo::SetFunctionName(scope_info.op_arrow(), name);
        }
        if Self::HasInferredName(this)
            && String_::length(Self::inferred_name(this).op_arrow()) != 0
            && ScopeInfo::InferredFunctionName(scope_info.op_arrow())
                .base
                .op_ne::<1>(Self::inferred_name(this).base.base)
        {
            ScopeInfo::SetInferredFunctionName(scope_info.op_arrow(), Self::inferred_name(this));
        }
        Self::set_name_or_scope_info(
            this,
            internal_Tagged_351e1::<Union_Smi_String__ScopeInfo, Tagged_Object>::internal_new_T_674_97d97::<ScopeInfo>(
                scope_info,
            ),
            kReleaseStore,
            mode,
        );
    }

    /// Set scope_info without moving the existing name onto the ScopeInfo.
    #[inline]
    pub unsafe fn set_raw_scope_info(
        this: *mut Self,
        scope_info: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_String__ScopeInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).name_or_scope_info_,
            this as *mut HeapObject,
            internal_Tagged_351e1::<Union_Smi_String__ScopeInfo, Tagged_Object>::internal_new_T_674_97d97::<ScopeInfo>(
                scope_info,
            ),
            mode,
        );
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> Tagged_Union_ScopeInfo_TheHole {
        internal_Cast_T_SourceLocation_520_aa431::<Union_ScopeInfo_5fcd, internal_Union_e13b5<ScopeInfo, TheHole>>(
            Self::raw_outer_scope_info_or_feedback_metadata(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Get the outer scope info whether this function is compiled or not.
    #[inline]
    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool {
        let mut info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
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
    pub unsafe fn GetOuterScopeInfo(this: *const Self) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        let mut info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut info) {
            return ScopeInfo::OuterScopeInfo(info.op_arrow());
        }
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<ScopeInfo, TheHole>, ScopeInfo>(
            Self::outer_scope_info(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn TryGetScopeInfoForMerge(this: *const Self) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                maybe_scope_info,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let maybe_outer_scope_info_or_feedback = Tagged_Object::new_TaggedImpl_1_usize(
            Self::raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(this, kAcquireLoad).base.base,
        );
        if IsScopeInfo(maybe_outer_scope_info_or_feedback) {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                maybe_outer_scope_info_or_feedback,
                SourceLocation::CurrentIfDebug(),
            );
        }
        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
            GetReadOnlyRoots().empty_scope_info(),
        )
    }

    #[inline]
    pub unsafe fn TryGetOuterScopeInfo(this: *const Self) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        let mut scope_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
        if TryCast_ScopeInfo_651f(Self::name_or_scope_info(this, kAcquireLoad), &raw mut scope_info) {
            if ScopeInfo::HasOuterScopeInfo(scope_info.op_arrow()) {
                return ScopeInfo::OuterScopeInfo(scope_info.op_arrow());
            }
            return internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
                GetReadOnlyRoots().empty_scope_info(),
            );
        }
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"BeforeGetOuterScopeInfo".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
        );
        let mut outer_scope_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
        if TryCast_ScopeInfo_1f02(
            Self::raw_outer_scope_info_or_feedback_metadata_AcquireLoadTag(this, kAcquireLoad),
            &raw mut outer_scope_info,
        ) {
            return outer_scope_info;
        }
        internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
            GetReadOnlyRoots().empty_scope_info(),
        )
    }

    /// [outer scope info] The outer scope info, needed to lazily parse this
    /// function.
    #[inline]
    pub unsafe fn set_outer_scope_info(this: *mut Self, value: Tagged_Union_ScopeInfo_TheHole, mode: WriteBarrierMode) {
        Self::set_raw_outer_scope_info_or_feedback_metadata(
            this,
            internal_Tagged_351e1::<Union_ScopeInfo_5fcd, Tagged_HeapObject>::internal_new_T_674_03053::<
                internal_Union_e13b5<ScopeInfo, TheHole>,
            >(value),
            mode,
        );
    }

    /// [feedback metadata] Metadata template for feedback vectors of instances of
    /// this function.
    #[inline]
    pub unsafe fn HasFeedbackMetadata(this: *const Self) -> bool {
        let raw = Self::raw_outer_scope_info_or_feedback_metadata(this);
        IsFeedbackMetadata(raw.base)
    }

    #[inline]
    pub unsafe fn feedback_metadata(this: *const Self) -> internal_Tagged_c3d49<FeedbackMetadata, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<Union_ScopeInfo_5fcd, FeedbackMetadata>(
            Self::raw_outer_scope_info_or_feedback_metadata(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn feedback_metadata_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<FeedbackMetadata, Tagged_HeapObject> {
        let value = internal_Cast_T_SourceLocation_520_31341::<Union_ScopeInfo_5fcd, FeedbackMetadata>(
            TaggedMember_92bb::internal_Acquire_Load_const_f16c1(
                &raw const (*this).outer_scope_info_or_feedback_metadata_,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        value
    }

    #[inline]
    pub unsafe fn set_feedback_metadata(
        this: *mut Self,
        value: internal_Tagged_c3d49<FeedbackMetadata, Tagged_HeapObject>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_92bb::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
            this as *mut HeapObject,
            internal_Tagged_351e1::<Union_ScopeInfo_5fcd, Tagged_HeapObject>::internal_new_T_674_418ab::<
                FeedbackMetadata,
            >(value),
            mode,
        );
    }

    /// Returns if this function has been compiled yet. Note: with bytecode
    /// flushing, any GC after this call is made could cause the function
    /// to become uncompiled. If you need to ensure the function remains compiled
    /// for some period of time, use IsCompiledScope instead.
    #[inline]
    pub unsafe fn is_compiled(this: *const Self) -> bool {
        Self::GetUntrustedData(this).base.op_ne::<1>(Smi::internal_FromEnum_T_92_7a213(builtin::CompileLazy).base)
            && !Self::HasUncompiledData(this, GetCurrentIsolateForSandbox())
    }

    /// Returns an IsCompiledScope which reports whether the function is compiled,
    /// and if compiled, will avoid the function becoming uncompiled while it is
    /// held.
    #[inline]
    pub unsafe fn is_compiled_scope_Isolate(this: *const Self, isolate: *mut Isolate) -> IsCompiledScope {
        IsCompiledScope::new_Tagged_SharedFunctionInfo(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn is_compiled_scope_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> IsCompiledScope {
        rt::local!(v_1, IsCompiledScope);
        IsCompiledScope::ctor(v_1, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), isolate);
        *v_1
    }
}

impl IsCompiledScope {
    #[inline]
    pub unsafe fn new_Tagged_SharedFunctionInfo(
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        let mut this = Self { retain_code_: MaybeHandle::<HeapObject>::new(), is_compiled_: false };
        let mut data_obj =
            SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data_obj, &raw mut code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data_obj,
                Code::bytecode_or_interpreter_data(code.op_arrow()),
            );
        }
        // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
        // there is DebugInfo, then it will hold both the debug and original
        // BytecodeArray strongly, so it doesn't matter which of those we hold.
        let mut bytecode = internal_Tagged_c3d49::<BytecodeArray, Tagged_HeapObject>::new();
        if TryCast_BytecodeArray_732f(data_obj, &raw mut bytecode) {
            this.retain_code_ =
                MaybeHandle::<HeapObject>::new_T_39::<BytecodeArray>(internal_handle_T_Isolate_ptr_72_3c72b::<
                    BytecodeArray,
                >(bytecode, isolate));
            this.is_compiled_ = true;
        } else {
            let mut interpreter_data = internal_Tagged_c3d49::<InterpreterData, Tagged_HeapObject>::new();
            if TryCast_InterpreterData_8c70(data_obj, &raw mut interpreter_data) {
                this.retain_code_ =
                    MaybeHandle::<HeapObject>::new_T_39::<BytecodeArray>(internal_handle_T_Isolate_ptr_72_3c72b::<
                        BytecodeArray,
                    >(
                        InterpreterData::bytecode_array(interpreter_data.op_arrow()),
                        isolate,
                    ));
                this.is_compiled_ = true;
            } else if IsUncompiledData(data_obj.base) {
                this.retain_code_ = MaybeHandle::<HeapObject>::new();
                this.is_compiled_ = false;
            } else {
                this.retain_code_ = MaybeHandle::<HeapObject>::new();
                this.is_compiled_ = SharedFunctionInfo::is_compiled(shared.op_arrow());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        isolate: *mut LocalIsolate,
    ) {
        (*this).retain_code_ = MaybeHandle::<HeapObject>::new();
        (*this).is_compiled_ = false;
        let mut data_obj =
            SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_LocalIsolate(isolate));
        let Default_ = IsCompiledScope_ctor_Lambda { this_: this, shared: &raw const shared };
        let mut data = internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new();
        if TryCast_TrustedObject_f079(data_obj, &raw mut data) {
            let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
            if TryCast_Code_TrustedObject_Tagged(data, &raw mut code) {
                Tagged_Union_Smi_TrustedObject::op_assign_232c(
                    &raw mut data_obj,
                    Code::bytecode_or_interpreter_data(code.op_arrow()),
                );
            }
            // Unlike GetBytecodeArray, we don't bother checking for DebugInfo here. If
            // there is DebugInfo, then it will hold both the debug and original
            // BytecodeArray strongly, so it doesn't matter which of those we hold.
            let mut bytecode = internal_Tagged_c3d49::<BytecodeArray, Tagged_HeapObject>::new();
            if TryCast_BytecodeArray_b73f(data, &raw mut bytecode) {
                (*this).retain_code_ = MaybeHandle::<HeapObject>::new_T_39::<BytecodeArray>(
                    LocalHeap::internal_NewPersistentHandle_T_91_692fb::<BytecodeArray>(
                        LocalIsolate::heap(isolate),
                        bytecode,
                    ),
                );
                (*this).is_compiled_ = true;
            } else {
                let mut interpreter_data = internal_Tagged_c3d49::<InterpreterData, Tagged_HeapObject>::new();
                if TryCast_InterpreterData_3adc(data, &raw mut interpreter_data) {
                    (*this).retain_code_ = MaybeHandle::<HeapObject>::new_T_39::<BytecodeArray>(
                        LocalHeap::internal_NewPersistentHandle_T_91_692fb::<BytecodeArray>(
                            LocalIsolate::heap(isolate),
                            InterpreterData::bytecode_array(interpreter_data.op_arrow()),
                        ),
                    );
                    (*this).is_compiled_ = true;
                } else if Is_UncompiledData_TrustedObject(data) {
                    (*this).retain_code_ = MaybeHandle::<HeapObject>::new();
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
    pub shared: *const internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
}

impl IsCompiledScope_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        (*(*this).this_).retain_code_ = MaybeHandle::<HeapObject>::new();
        (*(*this).this_).is_compiled_ = SharedFunctionInfo::is_compiled((*(*this).shared).op_arrow());
    }
}

impl IsBaselineCompiledScope {
    #[inline]
    pub unsafe fn new(
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) -> Self {
        let mut this = Self { retain_code_: MaybeHandle::<Code>::new(), is_compiled_: false };
        let data_obj = SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data_obj, &raw mut code) {
            this.retain_code_ =
                MaybeHandle::<Code>::new_T_39::<Code>(internal_handle_T_Isolate_ptr_72_3c72b::<Code>(code, isolate));
            this.is_compiled_ = true;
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
    pub unsafe fn api_func_data(this: *const Self) -> internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
            Self::GetUntrustedData(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn HasBytecodeArray(this: *const Self) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        // If the SFI has no trusted data, GetTrustedData() will return Smi::zero().
        if HeapObject::IsSmi::<internal_Union_e13b5<Smi, TrustedObject>>(data) {
            return false;
        }
        IsBytecodeArray(data.base) || IsInterpreterData(data.base) || IsCode(data.base)
    }

    #[inline]
    pub unsafe fn GetBytecodeArray_Isolate(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        let main_isolate = Isolate::GetMainThreadIsolateUnsafe(isolate);
        Self::GetBytecodeArrayInternal(this, main_isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArray_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
    ) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        rt::local!(mutex_guard, MutexGuardIfOffThread_LocalIsolate);
        MutexGuardIfOffThread_LocalIsolate::ctor(
            mutex_guard,
            LocalIsolate::shared_function_info_access(isolate),
            isolate,
        );
        let _mutex_guard = rt::guard(mutex_guard);
        let main_isolate = LocalIsolate::GetMainThreadIsolateUnsafe(isolate);
        Self::GetBytecodeArrayInternal(this, main_isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArrayForGC(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        // Can only be used during GC when all threads are halted.
        Self::GetBytecodeArrayInternal(this, isolate)
    }

    #[inline]
    pub unsafe fn GetBytecodeArrays(this: *const Self, isolate: *mut Isolate) -> SharedFunctionInfo_BytecodeArrays {
        let mut debug_info = Self::TryGetDebugInfo(this, isolate);
        if debug_info.base.base.base.base.base.__Cr_has_value_const_bef97()
            && DebugInfo::HasInstrumentedBytecodeArray(
                (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
            )
        {
            return {
                rt::local!(v_1, SharedFunctionInfo_BytecodeArrays);
                *(*v_1).original() = DebugInfo::OriginalBytecodeArray(
                    (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
                    isolate,
                );
                *(*v_1).active() = DebugInfo::DebugBytecodeArray(
                    (*optional_Tagged_DebugInfo::__Cr_value_f7c19(&raw mut debug_info)).op_arrow(),
                    isolate,
                );
                *v_1
            };
        }
        let active = Self::GetActiveBytecodeArray(this, isolate);
        {
            rt::local!(v_2, SharedFunctionInfo_BytecodeArrays);
            *(*v_2).original() = active;
            *(*v_2).active() = active;
            *v_2
        }
    }

    #[inline]
    pub unsafe fn GetBytecodeArrayInternal(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        Self::GetBytecodeArrays(this, isolate).original().read_unaligned()
    }

    #[inline]
    pub unsafe fn GetActiveBytecodeArray(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        let mut data = Self::GetTrustedData(this, IsolateForSandbox::new_Isolate(isolate));
        let mut baseline_code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data, &raw mut baseline_code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        }
        let mut bytecode_array = internal_Tagged_c3d49::<BytecodeArray, Tagged_HeapObject>::new();
        if TryCast_BytecodeArray_732f(data, &raw mut bytecode_array) {
            return bytecode_array;
        }
        InterpreterData::bytecode_array(SbxCast_InterpreterData_ba02(data, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn SetActiveBytecodeArray(
        this: *mut Self,
        bytecode: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        isolate: IsolateForSandbox,
    ) {
        // We don't allow setting the active bytecode array on baseline-optimized
        // functions. They should have been flushed earlier.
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

    /// Sets the bytecode for this SFI. This is only allowed when this SFI has not
    /// yet been compiled or if it has been "uncompiled", or in other words when
    /// there is no existing bytecode yet.
    #[inline]
    pub unsafe fn set_bytecode_array(
        this: *mut Self,
        bytecode: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        Self::SetTrustedData(
            this,
            internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<BytecodeArray>(
                bytecode,
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Like set_bytecode_array but allows overwriting existing bytecode.
    #[inline]
    pub unsafe fn overwrite_bytecode_array(
        this: *mut Self,
        bytecode: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        Self::SetTrustedData(
            this,
            internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<BytecodeArray>(
                bytecode,
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn InterpreterTrampoline(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        InterpreterData::interpreter_trampoline(Self::interpreter_data(this, isolate).op_arrow())
    }

    #[inline]
    pub unsafe fn HasInterpreterData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        let mut data = Self::GetTrustedData(this, isolate);
        let mut baseline_code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data, &raw mut baseline_code) {
            Tagged_Union_Smi_TrustedObject::op_assign_232c(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        }
        IsInterpreterData(data.base)
    }

    #[inline]
    pub unsafe fn interpreter_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject> {
        let mut data = Self::GetTrustedData(this, isolate);
        let mut baseline_code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data, &raw mut baseline_code) {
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
        interpreter_data: internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::SetTrustedData(
            this,
            internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<InterpreterData>(
                interpreter_data,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn HasBaselineCode(this: *const Self) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if TryCast_Tagged_Code_ptr::<TrustedObject>(data, &raw mut code) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn baseline_code(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        let isolate = GetCurrentIsolateForSandbox();
        let code = Self::internal_GetTrustedData_IsolateForSandbox_const_219_a25f1::<Code, 13>(this, isolate);
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::BASELINE);
        rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::BASELINE");
        code
    }

    #[inline]
    pub unsafe fn set_baseline_code(
        this: *mut Self,
        baseline_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        Self::SetTrustedData(
            this,
            internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Code>(
                baseline_code,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn FlushBaselineCode(this: *mut Self) {
        let new_data =
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_847ed::<
                internal_Union_e13b5<BytecodeArray, InterpreterData>,
            >(Code::bytecode_or_interpreter_data(Self::baseline_code(this, kAcquireLoad).op_arrow()));
        Self::SetTrustedData(
            this,
            internal_TrustedCast_T_SourceLocation_390_8b37f::<TrustedObject, ExposedTrustedObject>(
                new_data,
                SourceLocation::CurrentIfDebug(),
            ),
            UPDATE_WRITE_BARRIER,
        );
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

    /// Note: The accessors below will read a trusted pointer; when accessing it
    /// again, you must assume that it might have been swapped out e.g. by a
    /// concurrently running worker.
    #[inline]
    pub unsafe fn wasm_function_data(this: *const Self) -> internal_Tagged_c3d49<WasmFunctionData, Tagged_HeapObject> {
        // TODO(saelo): It would be nicer if the caller provided an
        // IsolateForSandbox.
        let isolate = GetCurrentIsolateForSandbox();
        Self::GetTrustedData_WasmFunctionData_8_9(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmExportedFunctionData, Tagged_HeapObject> {
        let isolate = GetCurrentIsolateForSandbox();
        Self::internal_GetTrustedData_IsolateForSandbox_const_219_a25f1::<WasmExportedFunctionData, 8>(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmCapiFunctionData, Tagged_HeapObject> {
        let isolate = GetCurrentIsolateForSandbox();
        Self::internal_GetTrustedData_IsolateForSandbox_const_219_4f84b::<
            WasmCapiFunctionData,
            { kWasmCapiFunctionDataTrustedPointerTag },
        >(this, isolate)
    }

    #[inline]
    pub unsafe fn wasm_resume_data(this: *const Self) -> internal_Tagged_c3d49<WasmResumeData, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmResumeData>(
            Self::GetUntrustedData(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// builtin corresponds to the auto-generated Builtin enum.
    #[inline]
    pub unsafe fn HasBuiltinId(this: *const Self) -> bool {
        let data = Self::GetUntrustedData(this);
        HeapObject::IsSmi_Object(data) && Builtins::IsBuiltinId(Smi::ToInt(data))
    }

    #[inline]
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        let id = Smi::ToInt(Self::GetUntrustedData(this));
        // The builtin id is read from the heap and so must be assumed to be
        // untrusted in the sandbox attacker model. As it is considered trusted by
        // e.g. `GetCode` (when fetching the code for this SFI), we validate it here.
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
    pub unsafe fn uncompiled_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject> {
        Self::internal_GetTrustedData_IsolateForSandbox_const_219_4f84b::<
            UncompiledData,
            { kUncompiledDataTrustedPointerTag },
        >(this, isolate)
    }

    #[inline]
    pub unsafe fn set_uncompiled_data(
        this: *mut Self,
        uncompiled_data: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::SetTrustedData(
            this,
            internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<UncompiledData>(
                uncompiled_data,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn HasUncompiledDataWithPreparseData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsUncompiledDataWithPreparseData(Self::GetTrustedData(this, isolate).base)
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<UncompiledDataWithPreparseData, Tagged_HeapObject> {
        let data = Self::uncompiled_data(this, isolate);
        // TODO(saelo): this SBXCHECK is needed because our type tags don't currently
        // support type hierarchies.
        SbxCast_f1e5(data, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasUncompiledDataWithoutPreparseData(this: *const Self, isolate: IsolateForSandbox) -> bool {
        IsUncompiledDataWithoutPreparseData(Self::GetTrustedData(this, isolate).base)
    }

    /// Clear out pre-parsed scope data from UncompiledDataWithPreparseData,
    /// turning it into UncompiledDataWithoutPreparseData.
    #[inline]
    pub unsafe fn ClearPreparseData(this: *mut Self, isolate: IsolateForSandbox) {
        let data = Self::uncompiled_data_with_preparse_data(this, isolate);
        // Trim off the pre-parsed scope data from the uncompiled data by swapping the
        // map, leaving only an uncompiled data without pre-parsed scope.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let heap = Isolate::heap(Isolate::Current());
        // We are basically trimming that object to its supertype, so recorded slots
        // within the object don't need to be invalidated.
        Heap::NotifyObjectLayoutChange(
            heap,
            data.base,
            &raw const no_gc,
            StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(false),
            0,
        );
        // Fill the remaining space with filler and clear slots in the trimmed area.
        let old_size = HeapObject::Size(data.op_arrow() as *const HeapObject);
        Heap::NotifyObjectSizeChange(
            heap,
            data.base,
            old_size,
            size_of::<UncompiledDataWithoutPreparseData>() as i32,
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true),
        );
        // Swap the map.
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            data.op_arrow() as *mut HeapObject,
            Heap::isolate(heap),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                GetReadOnlyRoots().uncompiled_data_without_preparse_data_map(),
            ),
            kReleaseStore,
        );
        // Ensure that the clear was successful.
    }
}

impl UncompiledData {
    #[inline]
    pub unsafe fn InitAfterBytecodeFlush(
        this: *mut Self,
        isolate: *mut Isolate,
        inferred_name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        start_position: i32,
        end_position: i32,
        gc_notify_updated_slot: *mut __Cr_function_fn_667c0,
    ) {
        Self::set_inferred_name(this, inferred_name, UPDATE_WRITE_BARRIER);
        __Cr_function_fn_667c0::__Cr_call_T_T_T_const_7be6d(
            gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*this).inferred_name_ as *const TaggedImpl<0, u32>,
            ),
            inferred_name.base,
        );
        Self::set_start_position(this, start_position);
        Self::set_end_position(this, end_position);
        ExposedTrustedObject::InitAndPublish(this as *mut ExposedTrustedObject, isolate);
    }
}

impl SharedFunctionInfo {
    /// The inferred_name is inferred from variable or property assignment of this
    /// function. It is used to facilitate debugging and profiling of JavaScript
    /// code written in OO style, where almost all functions are anonymous but are
    /// assigned to object properties.
    #[inline]
    pub unsafe fn HasInferredName(this: *mut Self) -> bool {
        let scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(scope_info) {
            return ScopeInfo::HasInferredFunctionName(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                    scope_info,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        Self::HasUncompiledData(this, GetCurrentIsolateForSandbox())
    }

    #[inline]
    pub unsafe fn inferred_name(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let maybe_scope_info = Self::name_or_scope_info(this, kAcquireLoad).base;
        if IsScopeInfo(maybe_scope_info) {
            let scope_info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                maybe_scope_info,
                SourceLocation::CurrentIfDebug(),
            );
            if ScopeInfo::HasInferredFunctionName(scope_info.op_arrow()) {
                let name = ScopeInfo::InferredFunctionName(scope_info.op_arrow());
                if IsString(name) {
                    return internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        name,
                        SourceLocation::CurrentIfDebug(),
                    );
                }
            }
        } else {
            let isolate = GetCurrentIsolateForSandbox();
            if Self::HasUncompiledData(this, isolate) {
                return UncompiledData::inferred_name(Self::uncompiled_data(this, isolate).op_arrow());
            }
        }
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
            GetReadOnlyRoots().empty_string(),
        )
    }

    /// Whether this function is defined in user-provided JavaScript code.
    #[inline]
    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool {
        let script_obj = Tagged_Object::new_TaggedImpl_1_usize(Self::script(this).base);
        if IsUndefined(script_obj) {
            return false;
        }
        let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
            script_obj,
            SourceLocation::CurrentIfDebug(),
        );
        Script::IsUserJavaScript(script.op_arrow())
    }

    /// Tells whether this function should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    #[inline]
    pub unsafe fn IsSubjectToDebugging(this: *const Self) -> bool {
        if Self::HasWasmExportedFunctionData(this, GetCurrentIsolateForSandbox()) {
            return false;
        }
        Self::IsUserJavaScript(this)
    }

    #[inline]
    pub unsafe fn CanDiscardCompiled(
        this: *const Self,
        out_data: *mut internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>,
    ) -> bool {
        let data = Self::GetTrustedData(this, GetCurrentIsolateForSandbox());
        // If the SFI has no trusted data, GetTrustedData() will return Smi::zero().
        if HeapObject::IsSmi::<internal_Union_e13b5<Smi, TrustedObject>>(data) {
            return false;
        }
        let mut discardable_data =
            internal_Tagged_351e1::<Union_BytecodeArray_0e2d, Tagged_HeapObject>::internal_new_2bde7();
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
    pub unsafe fn shared_info(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        (*this).shared_info_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_shared_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_SharedFunctionInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).shared_info_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn block_ids(this: *const Self) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
        (*this).block_ids_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_block_ids(
        this: *mut Self,
        value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_ByteArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).block_ids_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
        (*this).counts_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_counts(
        this: *mut Self,
        value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_ByteArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).counts_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn branches(this: *const Self) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
        (*this).branches_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_branches(
        this: *mut Self,
        value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_ByteArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).branches_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).name_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_name(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).name_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).schedule_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_schedule(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).schedule_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).code_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> Tagged_Smi { (*this).hash_.internal_load_const_f32e3() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_Smi::store_Tagged_Smi(&raw mut (*this).hash_, this as *mut HeapObject, value, SKIP_WRITE_BARRIER);
    }
}

impl SharedFunctionInfo {
    pub unsafe fn GetTrustedData(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Union_Smi_TrustedObject {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f::<TrustedObject>(
            TrustedPointerMember::<ExposedTrustedObject>::load_if_published(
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
            Script::id(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    Self::script(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        } else {
            0
        };
        hash_combine_i32_i32(start_pos, &raw const script_id) as u32
    }

    /// Initializes the SharedFunctionInfo after allocation. Leaves the
    /// SharedFunctionInfo in a state where it is safe for the GC to visit it.
    ///
    /// Important: These constructors MUST not allocate.
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, unique_id: i32) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data_ = TrustedPointerMember::<ExposedTrustedObject>::new();
        TaggedMember_Object::internal_ctor_Tagged_Smi_5efba(
            &raw mut (*this).untrusted_function_data_,
            Smi::internal_FromEnum_T_92_7a213(builtin::Illegal),
        );
        TaggedMember_Union_Smi_String__ScopeInfo::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).name_or_scope_info_,
            Self::kNoSharedNameSentinel,
        );
        TaggedMember_92bb::internal_ctor_T_77_b5e59::<TheHole>(
            &raw mut (*this).outer_scope_info_or_feedback_metadata_,
            AllocationWitness::roots(witness).the_hole_value(),
        );
        TaggedMember_HeapObject::internal_ctor_Undefined_Tagged_ReadOnly_Undefined_77_5d383(
            &raw mut (*this).script_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        (*this).length_ = 0;
        (*this).formal_parameter_count_ = JSParameterCount(0) as u16;
        (*this).function_token_offset_ = 0;
        (*this).expected_nof_properties_ = 0;
        (*this).flags2_ = SharedFunctionInfo_Flags2::new();
        (*this).flags_ =
            __Cr_atomic_d82f7::<SharedFunctionInfo_Flags, __Cr___atomic_base_Flags_0_f7ff6>::__Cr_new_T_e4ee5(
                SharedFunctionInfo_Flags::new().with_construct_as_builtin(true),
            );
        (*this).function_literal_id_ = atomic_i32::__Cr_new_T_c444d(kInvalidInfoId);
        (*this).unique_id_ = unique_id;
        (*this).age_ = atomic_u16::__Cr_new_T_c444d(0);
        (*this).feedback_slot_ = atomic_u16::__Cr_new_T_c444d(0);
        Self::UpdateFunctionMapIndex(this);
    }

    pub unsafe fn ctor_Tagged_SharedFunctionInfo(
        this: *mut Self,
        witness: *const AllocationWitness,
        other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        isolate: IsolateForSandbox,
    ) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).shared_function_info_map());
        (*this).trusted_function_data_ = TrustedPointerMember::<ExposedTrustedObject>::new();
        TaggedMember_Object::internal_ctor_Tagged_Smi_5efba(
            &raw mut (*this).untrusted_function_data_,
            Smi::internal_FromEnum_T_92_7a213(builtin::Illegal),
        );
        TaggedMember_Union_Smi_String__ScopeInfo::internal_ctor_Tagged_Smi_111e7(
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
        (*this).flags_ =
            __Cr_atomic_d82f7::<SharedFunctionInfo_Flags, __Cr___atomic_base_Flags_0_f7ff6>::__Cr_new_T_e4ee5(
                SharedFunctionInfo_Flags::new().with_construct_as_builtin(true),
            );
        (*this).function_literal_id_ = atomic_i32::__Cr_new_T_c444d(kInvalidInfoId);
        (*this).age_ = atomic_u16::__Cr_new_T_c444d(0);
        (*this).feedback_slot_ = atomic_u16::__Cr_new_T_c444d(0);
        Self::CopyFrom(this, other, isolate);
    }

    /// LINT.IfChange(GetSharedFunctionInfoCode)
    pub unsafe fn GetCode(this: *const Self, isolate: *mut Isolate) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        if Self::HasTrustedData(this) {
            let trusted_data = Self::GetTrustedData(this, IsolateForSandbox::new_Isolate(isolate));
            if IsBytecodeArray(trusted_data.base) {
                // Having a bytecode array means we are a compiled, interpreted function.
                return Builtins::code(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline);
            }
            let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
            if TryCast_Tagged_Code_ptr::<TrustedObject>(trusted_data, &raw mut code) {
                // Having baseline Code means we are a compiled, baseline function.
                let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::BASELINE);
                rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::BASELINE");
                return code;
            }
            if IsInterpreterData(trusted_data.base) {
                let mut code = Self::InterpreterTrampoline(this, IsolateForSandbox::new_Isolate(isolate));
                return code;
            }
            if IsUncompiledData(trusted_data.base) {
                // Having uncompiled data (with or without scope) means we need to
                // compile.
                return Builtins::code(Isolate::builtins(isolate), builtin::CompileLazy);
            }
            // Wasm functions (WasmExportedFunction and WasmCapiFunction) install their
            // wrapper code directly into the JSDispatchTable at creation time (and on
            // tier-up), rather than storing it on the SharedFunctionInfo.
            rt::check!(!IsWasmFunctionData(trusted_data.base), V8_Fatal, c"!IsWasmFunctionData(trusted_data)");
        } else {
            let untrusted_data = Self::GetUntrustedData(this);
            if HeapObject::IsSmi_Object(untrusted_data) {
                // Holding a Smi means we are a builtin.
                return Builtins::code(Isolate::builtins(isolate), Self::builtin_id(this));
            }
            if IsFunctionTemplateInfo(untrusted_data) {
                // Having a function template info means we are an API function.
                return Builtins::code(Isolate::builtins(isolate), builtin::HandleApiCallOrConstruct);
            }
            if IsWasmResumeData(untrusted_data) {
                if WasmResumeData::on_resume(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmResumeData>(
                        untrusted_data,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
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
    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:GetSharedFunctionInfoCode)

    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) {
        Self::ctor(
            this,
            internal_handle_T_Isolate_ptr_72_3c72b::<WeakFixedArray>(Script::infos(script.op_arrow()), isolate),
        );
    }

    pub unsafe fn ctor(this: *mut Self, infos: Handle<WeakFixedArray>) {
        (*this).infos_ = infos;
        (*this).index_ = 0;
    }

    pub unsafe fn Next(this: *mut Self) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        let infos_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).infos_.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        while (*this).index_ < infos_len {
            let raw = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                (*this).infos_.internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                {
                    let v_1 = (*this).index_;
                    (*this).index_ = v_1.wrapping_add(1);
                    v_1
                },
            );
            let mut heap_object = Tagged_HeapObject::new();
            if !raw
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut heap_object,
                )
                || !IsSharedFunctionInfo_Tagged_HeapObject(heap_object)
            {
                continue;
            }
            return internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                heap_object,
                SourceLocation::CurrentIfDebug(),
            );
        }
        internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new()
    }

    /// Reset the iterator to run on |script|.
    pub unsafe fn Reset(
        this: *mut Self,
        isolate: *mut Isolate,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) {
        (*this).infos_ =
            internal_handle_T_Isolate_ptr_72_3c72b::<WeakFixedArray>(Script::infos(script.op_arrow()), isolate);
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
        if Self::script(this).base.op_eq::<1>(script_object.base) {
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
            let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                script_object,
                SourceLocation::CurrentIfDebug(),
            );
            let list = Script::infos(script.op_arrow());
            // Release-store: this SFI was just allocated and initialised; the infos()
            // array is read concurrently by
            // BackgroundMergeTask::BeginMergeInBackground.
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_6ede2(list.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject, function_literal_id as u32, Tagged_MaybeObject::internal_new_T_674_249b7::<Self>(MakeWeak::<Self>(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))), kReleaseStore, kDefaultMode);
        } else {
            // Remove shared function info from old script's list.
            let old_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                Self::script(this),
                SourceLocation::CurrentIfDebug(),
            );
            let list = Script::infos(old_script.op_arrow());
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                list.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                function_literal_id as u32,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
                kDefaultMode,
            );
        }
        // Finally set new script.
        Self::set_script(this, script_object, kReleaseStore, UPDATE_WRITE_BARRIER);
    }

    /// Copy the data from another SharedFunctionInfo. Used for copying data into
    /// and out of a placeholder SharedFunctionInfo, for off-thread compilation
    /// which is not allowed to touch a main-thread-visible SharedFunctionInfo.
    pub unsafe fn CopyFrom(
        this: *mut Self,
        other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        isolate: IsolateForSandbox,
    ) {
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
                internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, ExposedTrustedObject>(
                    Self::GetTrustedData(other.op_arrow(), isolate),
                    SourceLocation::CurrentIfDebug(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::SetUntrustedData(this, Self::GetUntrustedData(other.op_arrow()), UPDATE_WRITE_BARRIER);
        }
        Self::set_feedback_slot(this, Self::feedback_slot(other.op_arrow()));
    }

    /// All DebugInfo accessors forward to the Debug object which stores DebugInfo
    /// objects in a sidetable.
    pub unsafe fn HasDebugInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasDebugInfo(Isolate::debug(isolate), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    /// Needs to be kept in sync with Scope::UniqueIdInScript and
    /// ScopeInfo::UniqueIdInScript.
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

    pub unsafe fn GetDebugInfo(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject> {
        *optional_Tagged_DebugInfo::__Cr_value_35947(&mut Debug::TryGetDebugInfo(
            Isolate::debug(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        ))
    }

    pub unsafe fn TryGetDebugInfo(this: *const Self, isolate: *mut Isolate) -> optional_Tagged_DebugInfo {
        Debug::TryGetDebugInfo(Isolate::debug(isolate), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    pub unsafe fn HasBreakInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasBreakInfo(Isolate::debug(isolate), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    pub unsafe fn BreakAtEntry(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::BreakAtEntry(Isolate::debug(isolate), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    pub unsafe fn HasCoverageInfo(this: *const Self, isolate: *mut Isolate) -> bool {
        Debug::HasCoverageInfo(Isolate::debug(isolate), internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    pub unsafe fn GetCoverageInfo(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<CoverageInfo, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<CoverageInfo, Undefined>, CoverageInfo>(
            DebugInfo::coverage_info(Self::GetDebugInfo(this, isolate).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// The function's name if it is non-empty, otherwise the inferred name.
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

    pub unsafe fn DebugName(
        isolate: *mut Isolate,
        shared: DirectHandle<Self>,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<String_> {
        if Self::HasWasmExportedFunctionData(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) && *StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation)
        {
            return Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    rt::scoped(Self::DebugNameCStr(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0
                        .get(),
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked();
        }
        let function_kind = Self::kind(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if IsClassInitializerFunction(function_kind) {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                if IsClassInstanceInitializerFunction(function_kind) {
                    FactoryBase::<Factory>::internal_instance_members_initializer_string_0a292(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )
                } else {
                    FactoryBase::<Factory>::internal_static_initializer_string_77982(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                },
            );
        }
        let mut function_name = Self::Name(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if String_::length(function_name.op_arrow()) == 0 {
            function_name = Self::inferred_name(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        internal_handle_T_Isolate_ptr_72_3c72b::<String_>(function_name, isolate)
    }

    /// Used for flags such as --turbo-filter.
    pub unsafe fn PassesFilter(this: *mut Self, raw_filter: *const i8) -> bool {
        // Filters are almost always "*", so check for that and exit quickly.
        if *raw_filter.add(0) as u8 == b'*' && *raw_filter.add(1) == 0 {
            return true;
        }
        PassesFilter(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                rt::scoped(Self::DebugNameCStr(this)).0.get(),
            ),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(raw_filter),
        )
    }

    /// [source code]: Source code for the function.
    pub unsafe fn HasSourceCode(this: *const Self) -> bool {
        !IsUndefined_Tagged_HeapObject(Self::script(this))
            && !IsUndefined_Tagged_HeapObject(
                Script::source(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        Self::script(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base,
            )
            && String_::length(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Script::source(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                            Self::script(this),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) > 0
    }

    /// Discard the compiled metadata. If called during GC then
    /// |gc_notify_updated_slot| should be used to record any slot updates.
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
                    internal_Tagged_351e1::<Union_ScopeInfo_5fcd, Tagged_HeapObject>::internal_new_T_674_418ab::<
                        ScopeInfo,
                    >(outer_scope_info),
                    UPDATE_WRITE_BARRIER,
                );
                __Cr_function_fn_667c0::__Cr_call_T_T_T_const_7be6d(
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
                    internal_Tagged_351e1::<Union_ScopeInfo_5fcd, Tagged_HeapObject>::internal_new_T_674_75701::<TheHole>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // TODO(rmcilroy): Possibly discard ScopeInfo here as well.
    }

    pub unsafe fn DiscardCompiled(isolate: *mut Isolate, shared_info: DirectHandle<Self>) {
        let inferred_name_val = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            Self::inferred_name(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let start_position = Self::StartPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let end_position = Self::EndPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut data = MaybeDirectHandle::<UncompiledData>::new();
        if !Self::HasUncompiledDataWithPreparseData(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            // Create a new UncompiledData, without pre-parsed scope.
            data = MaybeDirectHandle::<UncompiledData>::new_T_259::<UncompiledDataWithoutPreparseData>(FactoryBase::<Factory>::internal_NewUncompiledDataWithoutPreparseData_DirectHandle_String__i32_i32_12bb9(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_f08ef(inferred_name_val), start_position, end_position));
        }
        // If the GC runs after changing one but not both fields below, it could see
        // the SharedFunctionInfo in an unexpected state.
        {
            rt::temp!(t_1, __Cr_function_fn_667c0);
            Self::DiscardCompiledMetadata(
                shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                {
                    __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_8b724(
                        t_1.p(),
                        SharedFunctionInfo_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        // Replace compiled data with a new UncompiledData object.
        if Self::HasUncompiledDataWithPreparseData(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            // If this is uncompiled data with a pre-parsed scope data, we can just
            // clear out the scope data and keep the uncompiled data.
            Self::ClearPreparseData(
                shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            );
        } else {
            // Update the function data to point to the UncompiledData without preparse
            // data created above. Use the raw function data setter to avoid validity
            // checks, since we're performing the unusual task of decompiling.
            Self::SetTrustedData(
                shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                    UncompiledData,
                >(data.ToHandleChecked().internal_op_deref_const_6bcd5()),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn GetSourceCode(isolate: *mut Isolate, shared: DirectHandle<Self>) -> DirectHandle<Object> {
        if !Self::HasSourceCode(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Script::source(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        Self::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            source,
            Self::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32,
            Self::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32,
        ))
    }

    pub unsafe fn GetSourceCodeHarmony(isolate: *mut Isolate, shared: DirectHandle<Self>) -> Handle<Object> {
        if !Self::HasSourceCode(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let script_source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Script::source(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        Self::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let start_pos = Self::function_token_position(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let source = Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            script_source,
            start_pos as u32,
            Self::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32,
        );
        if !Self::is_wrapped(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Handle::<Object>::new_T_172::<String_>(source);
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendCStringLiteral::<10, 10>(builder, c"function ".as_ptr() as *const [i8; 10]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                Self::Name(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
        );
        IncrementalStringBuilder::AppendCharacter(builder, b'(');
        let args = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Script::wrapped_arguments(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    Self::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            isolate,
        );
        let argc = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            args.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..argc {
            if i > 0 {
                IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c", ".as_ptr() as *const [i8; 3]);
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            args.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
        }
        IncrementalStringBuilder::AppendCStringLiteral::<5, 5>(builder, c") {\n".as_ptr() as *const [i8; 5]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            DirectHandle::<String_>::internal_new_T_674_f08ef(source),
        );
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c"\n}".as_ptr() as *const [i8; 3]);
        let mut result = DirectHandle::<String_>::new();
        if IncrementalStringBuilder::Finish(builder, kDontThrow).internal_ToHandle_T_const_282_87837(&raw mut result) {
            return Handle::<Object>::new_T_172::<String_>(indirect_handle_Isolate_ptr::<String_>(result, isolate));
        }
        // This should be extremely rare (only when {source} is close to
        // String::kMaxLength), but it is reachable.
        Handle::<Object>::new_T_172::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"<too long to print>".as_ptr(),
                allocation_type::kYoung,
            ),
        )
    }

    /// Source size of this function.
    pub unsafe fn SourceSize(this: *mut Self) -> i32 { Self::EndPosition(this).wrapping_sub(Self::StartPosition(this)) }
}

/// Output the source code without any allocation in the heap.
pub unsafe fn op_shl_SourceCodeOf_ref(os: *mut ostream, v: *const SourceCodeOf) -> *mut ostream {
    let s = (*v).value;
    // For some native functions there is no source.
    if !SharedFunctionInfo::HasSourceCode(s.op_arrow()) {
        return op_shl_char_traits_i8_i8_ptr(os, c"<No Source>".as_ptr());
    }
    // Get the source for the script which this function came from.
    // Don't use Cast<String> because we don't want more assertion errors while
    // we are already creating a stack dump.
    let script_source =
        internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<String_, Undefined>, String_>(Script::source(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(s.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ));
    if !SharedFunctionInfo::is_toplevel(s.op_arrow()) {
        op_shl_char_traits_i8_i8_ptr(os, c"function ".as_ptr());
        let name = SharedFunctionInfo::Name(s.op_arrow());
        if String_::length(name.op_arrow()) > 0 {
            String_::PrintUC16(name.op_arrow(), os, 0, -1);
        }
    }
    let len =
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
    /// Disable (further) attempted optimization of all functions sharing this
    /// shared function info.
    pub unsafe fn DisableOptimization(this: *mut Self, isolate: *mut Isolate, reason: BailoutReason) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_disabled_optimization_reason(reason), kRelaxedStore);
        // Code should be the lazy compilation stub or else interpreted.
        Logger::CodeDisableOptEvent(
            Isolate::logger(isolate),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AbstractCode>(Self::abstract_code(this, isolate), isolate),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Self>(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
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

    /// Initialize a SharedFunctionInfo from a parsed or preparsed function
    /// literal.
    pub unsafe fn InitFromFunctionLiteral_Isolate(isolate: *mut Isolate, lit: *mut FunctionLiteral, is_toplevel: bool) {
        let raw_sfi = FunctionLiteral::shared_function_info(lit).internal_op_deref_const_a21ff();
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
        // FunctionKind must have already been set.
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
                Tagged_Union_ScopeInfo_TheHole::internal_new_T_674_418ab::<ScopeInfo>(
                    Scope::scope_info(outer_scope).internal_op_deref_const_a21ff(),
                ),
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
                Scope::scope_info(FunctionLiteral::scope(lit) as *const Scope).internal_op_deref_const_a21ff(),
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
        let raw_sfi = FunctionLiteral::shared_function_info(lit).internal_op_deref_const_a21ff();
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
        // FunctionKind must have already been set.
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
                Tagged_Union_ScopeInfo_TheHole::internal_new_T_674_418ab::<ScopeInfo>(
                    Scope::scope_info(outer_scope).internal_op_deref_const_a21ff(),
                ),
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
                Scope::scope_info(FunctionLiteral::scope(lit) as *const Scope).internal_op_deref_const_a21ff(),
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
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data: Handle<PreparseData> =
                ((**(scope_data as *const *const ProducedPreparseData_vtable)).Serialize)(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithPreparseDataAndJob>(FactoryBase::<Factory>::internal_NewUncompiledDataWithPreparseDataAndJob_DirectHandle_String__i32_i32_DirectHandle_Prepa_118e1(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit), DirectHandle::<PreparseData>::internal_new_T_674_f08ef(preparse_data)))
            } else {
                DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithPreparseData>(FactoryBase::<Factory>::internal_NewUncompiledDataWithPreparseData_DirectHandle_String__i32_i32_DirectHandle_Prepa_d62eb(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit), DirectHandle::<PreparseData>::internal_new_T_674_f08ef(preparse_data)))
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithoutPreparseDataWithJob>(FactoryBase::<Factory>::internal_NewUncompiledDataWithoutPreparseDataWithJob_DirectHandle_String__i32_i32_72d3f(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit)))
        } else {
            DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithoutPreparseData>(FactoryBase::<Factory>::internal_NewUncompiledDataWithoutPreparseData_DirectHandle_String__i32_i32_12bb9(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit)))
        };
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).internal_op_arrow_const_e867b().op_arrow(),
            data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CreateAndSetUncompiledData_LocalIsolate(isolate: *mut LocalIsolate, lit: *mut FunctionLiteral) {
        let scope_data = FunctionLiteral::produced_preparse_data(lit);
        let data: DirectHandle<UncompiledData> = if !scope_data.is_null() {
            let preparse_data: Handle<PreparseData> =
                ((**(scope_data as *const *const ProducedPreparseData_vtable)).Serialize_2)(scope_data, isolate);
            if FunctionLiteral::should_parallel_compile(lit) {
                DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithPreparseDataAndJob>(FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithPreparseDataAndJob_DirectHandle_String__i32_i32_DirectHandle_Prepa_fc7ab(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit), DirectHandle::<PreparseData>::internal_new_T_674_f08ef(preparse_data)))
            } else {
                DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithPreparseData>(FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithPreparseData_DirectHandle_String__i32_i32_DirectHandle_Prepa_3833a(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit), DirectHandle::<PreparseData>::internal_new_T_674_f08ef(preparse_data)))
            }
        } else if FunctionLiteral::should_parallel_compile(lit) {
            DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithoutPreparseDataWithJob>(FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithoutPreparseDataWithJob_DirectHandle_String__i32_i32_deebc(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit)))
        } else {
            DirectHandle::<UncompiledData>::new_T_669::<UncompiledDataWithoutPreparseData>(FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithoutPreparseData_DirectHandle_String__i32_i32_5461d(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(FunctionLiteral::GetInferredName_LocalIsolate_ptr(lit, isolate)), FunctionLiteral::start_position(lit), FunctionLiteral::end_position(lit)))
        };
        Self::set_uncompiled_data(
            FunctionLiteral::shared_function_info(lit).internal_op_arrow_const_e867b().op_arrow(),
            data.internal_op_deref_const_6bcd5(),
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

    /// Updates the expected number of properties based on estimate from parser.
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

    /// Sets the FunctionTokenOffset field based on the given token position and
    /// start position.
    pub unsafe fn SetFunctionTokenPosition(this: *mut Self, function_token_position: i32, start_position: i32) {
        let mut offset: i32 = if function_token_position == kNoSourcePosition {
            0
        } else {
            start_position.wrapping_sub(function_token_position)
        };
        if offset > Self::kMaximumFunctionTokenOffset {
            offset = Self::kFunctionTokenOutOfRange as i32;
        }
        Self::set_raw_function_token_offset(this, offset as u16);
    }

    pub unsafe fn StartPosition(this: *const Self) -> i32 {
        let mut info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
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
            let function = vector_WasmFunction::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(instance_data.op_arrow())).functions,
                func_index as usize,
            );
            return (*function).code.offset() as i32;
        }
        kNoSourcePosition
    }

    pub unsafe fn EndPosition(this: *const Self) -> i32 {
        let mut info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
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
            let function = vector_WasmFunction::op_index_const(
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

    pub unsafe fn EnsureBytecodeArrayAvailable(
        isolate: *mut Isolate,
        shared_info: Handle<Self>,
        is_compiled_scope: *mut IsCompiledScope,
        flag: StrongAlias<CreateSourcePositionsTag, bool>,
    ) {
        if !Self::HasBytecodeArray(shared_info.internal_op_arrow_const_e867b().op_arrow()) {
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
                &mut Self::is_compiled_scope_Isolate(shared_info.internal_op_arrow_const_e867b().op_arrow(), isolate),
            );
        }
    }

    pub unsafe fn EnsureSourcePositionsAvailable(mut isolate: *mut Isolate, shared_info: DirectHandle<Self>) {
        if Self::CanCollectSourcePosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
            let mut exception_scope =
                __Cr_optional_695cf::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_new_5e35f();
            let _exception_scope = rt::guard(&raw mut exception_scope);
            if Isolate::has_exception(isolate) {
                __Cr_optional_695cf::<Isolate_ExceptionScope, __optional_move_base_ExceptionScope_0>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_80816(&raw mut exception_scope, &raw mut isolate);
            }
            Compiler::CollectSourcePositions(isolate, shared_info);
        }
    }

    /// Sets the bytecode in {shared}'s DebugInfo as the bytecode to
    /// be returned by following calls to GetActiveBytecodeArray. Stores a
    /// reference to the original bytecode in the DebugInfo.
    pub unsafe fn InstallDebugBytecode(shared: DirectHandle<Self>, isolate: *mut Isolate) {
        let original_bytecode_array = DirectHandle::<BytecodeArray>::internal_new_T_Isolate_ptr_439a9(
            Self::GetBytecodeArray_Isolate(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate),
            isolate,
        );
        let debug_bytecode_array = Factory::CopyBytecodeArray(Isolate::factory(isolate), original_bytecode_array);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access(isolate)));
            let debug_info = Self::GetDebugInfo(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
            DebugInfo::set_original_bytecode_array(
                debug_info.op_arrow(),
                original_bytecode_array.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            DebugInfo::set_debug_bytecode_array(
                debug_info.op_arrow(),
                debug_bytecode_array.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            Self::SetActiveBytecodeArray(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                debug_bytecode_array.internal_op_deref_const_6bcd5(),
                IsolateForSandbox::new_Isolate(isolate),
            );
        }
    }

    /// Removes the debug bytecode and restores the original bytecode to be
    /// returned by following calls to GetActiveBytecodeArray.
    pub unsafe fn UninstallDebugBytecode(
        shared: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access(isolate)));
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

    pub unsafe fn EnsureOldForTesting(sfi: internal_Tagged_c3d49<Self, Tagged_HeapObject>) {
        Self::set_age(sfi.op_arrow(), Self::kMaxAge);
    }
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
    pub trusted_function_data_: TrustedPointerMember<ExposedTrustedObject>,
    /// Set the function data to the "illegal" builtin by default. Ideally we'd use
    /// some sort of "uninitialized" marker here, but it's cheaper to use a valid
    /// builtin and avoid having to do uninitialized checks elsewhere.
    pub untrusted_function_data_: TaggedMember_Object,
    /// Set the name to the no-name sentinel, this can be updated later.
    pub name_or_scope_info_: TaggedMember_Union_Smi_String__ScopeInfo,
    pub outer_scope_info_or_feedback_metadata_: TaggedMember_92bb,
    pub script_: TaggedMember_HeapObject,
    pub length_: u16,
    pub formal_parameter_count_: u16,
    pub function_token_offset_: u16,
    pub expected_nof_properties_: u8,
    pub flags2_: SharedFunctionInfo_Flags2,
    /// All flags default to false or 0, except ConstructAsBuiltinBit just because
    /// we're using the kIllegal builtin.
    pub flags_: __Cr_atomic_d82f7<SharedFunctionInfo_Flags, __Cr___atomic_base_Flags_0_f7ff6>,
    pub function_literal_id_: atomic_i32,
    pub unique_id_: i32,
    pub age_: atomic_u16,
    pub feedback_slot_: atomic_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Flags {
    pub base: BitFieldGroup<SharedFunctionInfo_Flags, u32>,
}

impl SharedFunctionInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.base.internal_get_const_64_83407::<0, 5, { BitField_FunctionKind_0_5::base_kMask_ab845 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base.internal_with_T_const_70_87755::<0, 5, { BitField_FunctionKind_0_5::base_kMask_ab845 }, { base_kShift_185f4 }>(value)
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool {
        self.base.internal_get_const_64_fa84f::<6, { BitField_bool_6_1::base_kMask_f0941 }>()
    }

    #[inline]
    pub unsafe fn with_is_strict(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_691bb::<6, { BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_class_constructor(self) -> bool {
        self.base.internal_get_const_64_fa84f::<10, { BitField_bool_10_1::base_kMask_687a2 }>()
    }

    #[inline]
    pub unsafe fn with_is_class_constructor(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_691bb::<10, { BitField_bool_10_1::base_kMask_687a2 }, { base_kShift_f0bc7 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn function_map_index(self) -> u32 {
        self.base.internal_get_const_64_3de9d::<13, 5, { BitField_u32_13_5::base_kMask_c0205 }, { base_kShift_6949d }>()
    }

    #[inline]
    pub unsafe fn with_function_map_index(self, value: u32) -> Self { self.base.with_BitField_u32_13_5(value) }

    #[inline]
    pub unsafe fn disabled_optimization_reason(self) -> BailoutReason {
        self.base.internal_get_const_64_83407::<18, 4, { BitField_BailoutReason_18_4::base_kMask_41869 }, { base_kShift_28f21 }>()
    }

    #[inline]
    pub unsafe fn with_disabled_optimization_reason(self, value: BailoutReason) -> Self {
        self.base.internal_with_T_const_70_87755::<18, 4, { BitField_BailoutReason_18_4::base_kMask_41869 }, { base_kShift_28f21 }>(value)
    }

    #[inline]
    pub unsafe fn construct_as_builtin(self) -> bool {
        self.base.internal_get_const_64_fa84f::<23, { BitField_bool_23_1::base_kMask_d28f5 }>()
    }

    #[inline]
    pub unsafe fn with_construct_as_builtin(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_691bb::<23, { BitField_bool_23_1::base_kMask_d28f5 }, { base_kShift_ac8b2 }>(
                value,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Flags2 {
    pub base: BitFieldGroup<SharedFunctionInfo_Flags2, u8>,
}

impl SharedFunctionInfo_Flags2 {
    #[inline]
    pub unsafe fn new_u8(p1: u8) -> Self { Self { base: BitFieldGroup::<Self, u8>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::internal_new_d5d25() } }

    #[inline]
    pub unsafe fn cached_tiering_decision(self) -> CachedTieringDecision { self.base.get_3f28() }

    #[inline]
    pub unsafe fn with_cached_tiering_decision(self, value: CachedTieringDecision) -> Self {
        self.base.with_b4f0(value)
    }
}

impl SharedFunctionInfo {
    pub const kNoSharedNameSentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 0 } };

    pub const kMaxAge: u16 = 65535;

    pub const kTrustedDataTrustedPointerRange: TagRange = kSFITrustedDataTrustedPointerRange;
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_BytecodeArrays {
    pub original_bytes: [u8; 8],
    pub active_bytes: [u8; 8],
}

impl SharedFunctionInfo_BytecodeArrays {
    #[inline(always)]
    pub unsafe fn original(&self) -> *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        &raw const *self as *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>
    }

    #[inline(always)]
    pub unsafe fn active(&self) -> *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
        (&raw const *self as *mut u8).add(8) as *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_Lambda {
    pub _empty: u8,
}

pub type SharedFunctionInfo_Inlineability = u32;
impl SharedFunctionInfo {
    /// Different reasons for not being inlineable:
    pub const kHasNoScript: SharedFunctionInfo_Inlineability = 0;
    pub const kNeedsBinaryCoverage: SharedFunctionInfo_Inlineability = 1;
    pub const kIsBuiltin: SharedFunctionInfo_Inlineability = 2;
    pub const kIsNotUserCode: SharedFunctionInfo_Inlineability = 3;
    pub const kHasNoBytecode: SharedFunctionInfo_Inlineability = 4;
    pub const kExceedsBytecodeLimit: SharedFunctionInfo_Inlineability = 5;
    pub const kMayContainBreakPoints: SharedFunctionInfo_Inlineability = 6;
    pub const kHasOptimizationDisabled: SharedFunctionInfo_Inlineability = 7;
    /// Actually inlineable!
    pub const kIsInlineable: SharedFunctionInfo_Inlineability = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_ScriptIterator {
    pub infos_: Handle<WeakFixedArray>,
    pub index_: u32,
}

impl SharedFunctionInfo {
    /// Constants.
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

/// Printing support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceCodeOf {
    pub value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    pub max_length: i32,
}

impl SourceCodeOf {
    #[inline]
    pub unsafe fn new(v: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, max: i32) -> Self {
        Self { value: v, max_length: max }
    }
}

/// IsCompiledScope enables a caller to check if a function is compiled, and
/// ensure it remains compiled (i.e., doesn't have it's bytecode flushed) while
/// the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCompiledScope {
    pub retain_code_: MaybeHandle<HeapObject>,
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
    pub unsafe fn new() -> Self { Self { retain_code_: MaybeHandle::<HeapObject>::new(), is_compiled_: false } }

    #[inline]
    pub unsafe fn is_compiled(self) -> bool { self.is_compiled_ }
}

/// IsBaselineCompiledScope enables a caller to check if a function is baseline
/// compiled, and ensure it remains compiled (i.e., doesn't have it's baseline
/// code flushed) while the scope is retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBaselineCompiledScope {
    pub retain_code_: MaybeHandle<Code>,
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

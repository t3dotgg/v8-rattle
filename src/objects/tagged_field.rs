// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h, src/objects/tagged-field.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::memory::{
    ReadUnalignedValue_Float64_i8_ptr, ReadUnalignedValue_usize, WriteUnalignedValue_Float64,
    WriteUnalignedValue_i8_ptr,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::RelaxedStoreTag;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::numbers::hash_seed::HashSeed_Data;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo_Flags;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{
    CoverageInfo, DebugInfo_DebuggerHints, DebugInfo_Flags, StackFrameInfo_Flags, StackTraceInfo,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, WeakArrayList,
    WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedIntegerArrayBase, TrustedByteArray, TrustedFixedAddressArray,
};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{NameToIndexHashTable, ObjectHashTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_date_time_format::JSDateTimeFormat_Flags;
use crate::src::objects::js_display_names::{DisplayNamesInternal, JSDisplayNames_Flags};
use crate::src::objects::js_disposable_stack::JSDisposableStackBase_Status;
use crate::src::objects::js_duration_format::{JSDurationFormat_DisplayFlags, JSDurationFormat_StyleFlags};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{AsyncGeneratorRequest, JSGeneratorObject};
use crate::src::objects::js_list_format::JSListFormat_Flags;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRules_Flags;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_promise::{JSPromise, JSPromise_Flags};
use crate::src::objects::js_regexp::{IrRegExpData_Bits, RegExpDataWrapper};
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat_Flags;
use crate::src::objects::js_segment_iterator::JSSegmentIterator_Flags;
use crate::src::objects::js_segmenter::JSSegmenter_Flags;
use crate::src::objects::js_segments::JSSegments_Flags;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSFinalizationRegistry_Flags, WeakCell};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TrustedManaged};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject_Flags;
use crate::src::objects::prototype_info::PrototypeInfo_Flags;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, Script_Flags};
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest_Flags, SourceTextModule, SourceTextModule_Flags};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    ReadOnly, Tagged_5b87, Tagged_8a87, Tagged_8d14, Tagged_9f24, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object,
    Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_Undefined, Tagged_Smi, Tagged_Union_Name_Undefined,
    Tagged_Union_Smi_BytecodeArray, Tagged_Union_Smi_TrustedObject, internal_Tagged_351e1, internal_Tagged_c3d49,
    internal_Tagged_c7fbf,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{
    FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, ObjectTemplateInfo_Flags, TemplateInfo_Flags,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{
    JSAny, JSCallable, MaybeObject, Union_1fd9, Union_FixedArray_8262, Union_FixedArray_BreakPoint_Undefined,
    Union_JSBoundFunction_d7f0, Union_JSPromise_98dd, Union_JSReceiver_Map_Tuple2_TheHole, Union_Null_Weak_Map,
    Union_ScopeInfo_5fcd, Union_Smi_5528, Union_Smi_57b0, Union_Smi_79d6, Union_Smi_Cell_Weak_JSArrayBufferView,
    Union_Smi_FixedArray_Undefined, Union_Smi_FixedArray_bcbc, Union_Smi_Foreign_Undefined, Union_Smi_HeapNumber_0d75,
    Union_Smi_HeapNumber_66d4, Union_Smi_HeapNumber_912c, Union_Smi_HeapNumber_BigInt_Undefined,
    Union_Smi_InterceptorInfo_Undefined, Union_Smi_Map_Weak_Map_07c1, Union_Smi_String__ScopeInfo, Union_Smi_b316,
    Union_Symbol_JSReceiver_Undefined, Union_Undefined_7b86, Union_Undefined_b0bf, internal_Union_e13b5,
};
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WireBytesRef;
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmDispatchTable, WasmDispatchTableData, WasmDispatchTableForImports,
    WasmFuncRef, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmModuleObject, WasmStackObject,
    WasmStruct, WasmSuspenderObject, WasmTrustedInstanceData,
};

impl<T: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<MainCage>> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_b6ae5(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(tagged_value)
    }

    #[inline]
    pub unsafe fn internal_ctor_Tagged_Smi_111e7(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_9cb09(
            this,
            internal_Tagged_351e1::<T, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(value),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_T_77_b5e59<U: Copy>(
        this: *mut Self,
        value: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_ebc5f(
            this,
            internal_Tagged_351e1::<T, Tagged_HeapObject>::internal_new_T_674_75701::<U>(value),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_T_77_4f343<U: Copy>(
        this: *mut Self,
        value: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_9cb09(
            this,
            internal_Tagged_351e1::<T, Tagged_Object>::internal_new_T_674_d916f::<U>(value),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AllocationWitness_ref_T_b078b(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AllocationWitness_ref_T_e5ded(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AllocationWitness_ref_T_f6ca3(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: internal_Tagged_351e1<T, Tagged_Object>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_load_const_2c95f(self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()),
        )
    }

    #[inline]
    pub unsafe fn internal_load_const_f543d(self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        internal_Tagged_351e1::<T, Tagged_HeapObject>::internal_new_usize_eb8cf(
            Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()),
        )
    }

    #[inline]
    pub unsafe fn internal_load_const_8b84d(self) -> internal_Tagged_351e1<T, Tagged_Object> {
        internal_Tagged_351e1::<T, Tagged_Object>::internal_new_usize_380c7(Self::internal_tagged_to_full_u32_b6ae5(
            self.base.ptr(),
        ))
    }

    #[inline]
    pub unsafe fn internal_load_const_02703(self) -> internal_Tagged_351e1<T, TaggedImpl<0, usize>> {
        internal_Tagged_351e1::<T, TaggedImpl<0, usize>>::internal_new_usize_dcead(
            Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()),
        )
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_a4133(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_52493(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_ebc5f(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ae5cb(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_9cb09(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ba08d(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_c0591(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_881c1(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_4fbeb(this: *const Self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Relaxed_Load_const_u32(
                TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
            )),
        )
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_b762b(this: *const Self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        internal_Tagged_351e1::<T, Tagged_HeapObject>::internal_new_usize_eb8cf(
            Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Relaxed_Load_const_u32(
                TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
            )),
        )
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_9bd37(this: *const Self) -> internal_Tagged_351e1<T, Tagged_Object> {
        internal_Tagged_351e1::<T, Tagged_Object>::internal_new_usize_380c7(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Relaxed_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_c13ad(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_7aa41(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_52493(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_a17a5(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ba08d(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_97f7b(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_881c1(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_00ee9(this: *const Self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
                TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
            )),
        )
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_f16c1(this: *const Self) -> internal_Tagged_351e1<T, Tagged_HeapObject> {
        internal_Tagged_351e1::<T, Tagged_HeapObject>::internal_new_usize_eb8cf(
            Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
                TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
            )),
        )
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_749db(this: *const Self) -> internal_Tagged_351e1<T, Tagged_Object> {
        internal_Tagged_351e1::<T, Tagged_Object>::internal_new_usize_380c7(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Acquire_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_5500f(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_no_write_barrier_T_e0d41(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_52493(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_no_write_barrier_T_35851(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ae5cb(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_no_write_barrier_T_e8799(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ba08d(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_1167b(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_no_write_barrier_T_5af8f(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_881c1(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_store_no_write_barrier_T_c0591(
        this: *mut Self,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_97f7b(this, value);
    }

    #[inline]
    pub unsafe fn internal_Release_Store_no_write_barrier_T_e0d41(
        this: *mut Self,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Release_Store_no_write_barrier_T_35851(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Release_Store_no_write_barrier_T_5af8f(
        this: *mut Self,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
    ) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_52493(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_0ed4d::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ae5cb(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_b8bb1::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ba08d(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_2cb8f::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_881c1(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_23727::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<0, u32>::internal_new_bac49(), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<TrustedCage>> {
    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_be73d(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(tagged_value)
    }

    #[inline]
    pub unsafe fn internal_load_const_c9841(self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_be73d(self.base.ptr()),
        )
    }

    #[inline]
    pub unsafe fn internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_a4133(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_20739(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_20739(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::internal_ForProtectedPointer_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_a7c91::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_42b70(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::DecompressTaggedSigned(tagged_value)
    }

    #[inline]
    pub unsafe fn internal_ctor_Tagged_Smi_daa5d(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::store_no_write_barrier_Tagged_Smi(this, value);
    }

    #[inline]
    pub unsafe fn internal_load_const_f32e3(self) -> Tagged_Smi {
        Tagged_Smi::new_usize(Self::internal_tagged_to_full_u32_42b70(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store_Tagged_Smi(this: *mut Self, host: *mut HeapObject, value: Tagged_Smi, mode: WriteBarrierMode) {
        Self::store_no_write_barrier_Tagged_Smi(this, value);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_d857f(this: *const Self) -> Tagged_Smi {
        Tagged_Smi::new_usize(Self::internal_tagged_to_full_u32_42b70(AsAtomicImpl::<i32>::Relaxed_Load_const_u32(
            TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
        )))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Smi(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Smi,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier_Tagged_Smi(this, value);
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_11e33(this: *const Self) -> Tagged_Smi {
        Tagged_Smi::new_usize(Self::internal_tagged_to_full_u32_42b70(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
        )))
    }

    #[inline]
    pub unsafe fn Release_Store_Tagged_Smi(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Smi,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier_Tagged_Smi(this, value);
    }

    #[inline]
    pub unsafe fn store_no_write_barrier_Tagged_Smi(this: *mut Self, value: Tagged_Smi) {
        Self::Relaxed_Store_no_write_barrier_Tagged_Smi(this, value);
    }

    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier_Tagged_Smi(this: *mut Self, value: Tagged_Smi) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_no_write_barrier_Tagged_Smi(this: *mut Self, value: Tagged_Smi) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl<T: Copy, U: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionSchemeImpl::<U>::CompressObject(value) }

    #[inline]
    pub unsafe fn internal_store_no_write_barrier_T_a4133(
        this: *mut Self,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_7aa41(this, value);
    }

    #[inline]
    pub unsafe fn internal_store_no_write_barrier_T_ebc5f(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_bd92d(this, value);
    }

    #[inline]
    pub unsafe fn internal_store_no_write_barrier_T_9cb09(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_Object>,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_a17a5(this, value);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_no_write_barrier_T_7aa41(
        this: *mut Self,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_no_write_barrier_T_bd92d(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_no_write_barrier_T_a17a5(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_Object>,
    ) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_no_write_barrier_T_97f7b(
        this: *mut Self,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
    ) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn internal_Release_Store_no_write_barrier_T_e8799(
        this: *mut Self,
        value: internal_Tagged_351e1<T, Tagged_Object>,
    ) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn internal_ctor_Tagged_Smi_5efba(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::store_no_write_barrier_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base));
    }

    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_Object(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_Object,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::store_Tagged_Object(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_Object_RelaxedStor(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_Object,
        p3: RelaxedStoreTag,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::Relaxed_Store_Tagged_Object(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_load_const_8fdac(self) -> Tagged_Object {
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store_Tagged_Object(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier_Tagged_Object(this, value);
        Self::WriteBarrier_Tagged_Object(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_40312(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Relaxed_Load_const_u32(
            TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
        )))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Object(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier_Tagged_Object(this, value);
        Self::WriteBarrier_Tagged_Object(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_917a3(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_b6ae5(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
        )))
    }

    #[inline]
    pub unsafe fn Release_Store_Tagged_Object(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier_Tagged_Object(this, value);
        Self::WriteBarrier_Tagged_Object(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_no_write_barrier_Tagged_Object(this: *mut Self, value: Tagged_Object) {
        Self::Relaxed_Store_no_write_barrier_Tagged_Object(this, value);
    }

    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier_Tagged_Object(this: *mut Self, value: Tagged_Object) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_no_write_barrier_Tagged_Object(this: *mut Self, value: Tagged_Object) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn WriteBarrier_Tagged_Object(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Object(host, this as *mut TaggedImpl<0, u32>, value, mode);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn internal_ctor_Tagged_Smi_a7638(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_c0591(
            this,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(value),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Undefined_Tagged_ReadOnly_Undefined_77_64d2b(
        this: *mut Self,
        value: Tagged_ReadOnly_Undefined,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_c0591(
            this,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(value),
        );
    }

    #[inline]
    pub unsafe fn internal_load_const_41185(self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_40835(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Relaxed_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_fb74b(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Acquire_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn ctor_FixedArray(this: *mut Self, value: Tagged_ReadOnly_FixedArray) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_a4133(
            this,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(value),
        );
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn internal_ctor_Undefined_Tagged_ReadOnly_Undefined_77_5d383(
        this: *mut Self,
        value: Tagged_ReadOnly_Undefined,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::store_no_write_barrier_Tagged_HeapObject(this, value.base.base);
    }

    #[inline]
    pub unsafe fn internal_load_const_045f7(self) -> Tagged_HeapObject {
        Tagged_HeapObject::new_usize(Self::internal_tagged_to_full_u32_b6ae5(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store_Tagged_HeapObject(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier_Tagged_HeapObject(this, value);
        Self::WriteBarrier_Tagged_HeapObject(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_Acquire_Load_const_a54b7(this: *const Self) -> Tagged_HeapObject {
        Tagged_HeapObject::new_usize(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Acquire_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn Release_Store_Tagged_HeapObject(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier_Tagged_HeapObject(this, value);
        Self::WriteBarrier_Tagged_HeapObject(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_no_write_barrier_Tagged_HeapObject(this: *mut Self, value: Tagged_HeapObject) {
        Self::Relaxed_Store_no_write_barrier_Tagged_HeapObject(this, value);
    }

    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier_Tagged_HeapObject(this: *mut Self, value: Tagged_HeapObject) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn Release_Store_no_write_barrier_Tagged_HeapObject(this: *mut Self, value: Tagged_HeapObject) {
        AsAtomicImpl::<i32>::Release_Store_u32(
            TaggedImpl::<0, u32>::ptr_location(this as *mut TaggedImpl<0, u32>),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn WriteBarrier_Tagged_HeapObject(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_HeapObject(host, this as *mut TaggedImpl<0, u32>, value, mode);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn internal_ctor_T_77_39d19<U: Copy>(
        this: *mut Self,
        value: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        TaggedMember_Object::store_no_write_barrier_Tagged_Object(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base),
        );
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_8a87(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_8a87,
    ) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::store_Tagged_8a87(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn internal_load_const_58be2(self) -> Tagged_8a87 {
        Tagged_8a87::internal_new_usize_eb8cf(Self::internal_tagged_to_full_u32_be73d(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store_Tagged_8a87(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_8a87,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_ebc5f(this, value);
        Self::WriteBarrier_Tagged_8a87(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn WriteBarrier_Tagged_8a87(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_8a87,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_f265(host, this as *mut TaggedImpl<0, u32>, value, mode);
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn internal_load_const_323bb(self) -> Tagged_Union_Smi_BytecodeArray {
        Tagged_Union_Smi_BytecodeArray::internal_new_usize_380c7(Self::internal_tagged_to_full_u32_be73d(
            self.base.ptr(),
        ))
    }

    #[inline]
    pub unsafe fn store_Tagged_Union_Smi_BytecodeArray(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        Self::internal_store_no_write_barrier_T_9cb09(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_45f19(this, host, value, mode);
    }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_1c205(this: *const Self) -> Tagged_5b87 {
        Tagged_5b87::internal_new_usize_dcead(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Relaxed_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_10d09(this: *const Self) -> Tagged_8d14 {
        Tagged_8d14::internal_new_usize_dcead(Self::internal_tagged_to_full_u32_be73d(
            AsAtomicImpl::<i32>::Relaxed_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_8d14(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_8d14,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_97f7b(this, value);
        Self::WriteBarrier_Tagged_8d14(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn WriteBarrier_Tagged_8d14(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_8d14,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_080e(host, this as *mut TaggedImpl<0, u32>, value, mode);
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_d7d61(this: *const Self) -> Tagged_Union_Smi_TrustedObject {
        Tagged_Union_Smi_TrustedObject::internal_new_usize_380c7(Self::internal_tagged_to_full_u32_be73d(
            AsAtomicImpl::<i32>::Relaxed_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Union_Smi_TrustedObject(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_a17a5(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_45f19(this, host, value, mode);
    }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Union_Name_Undefined(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Name_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Relaxed_Store_no_write_barrier_T_bd92d(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_ae5cb(this, host, value, mode);
    }
}

impl<T: Copy> TaggedMember<internal_Union_e13b5<Smi, T>, V8HeapCompressionSchemeImpl<TrustedCage>> {
    #[inline]
    pub unsafe fn internal_Acquire_Load_const_25723(
        this: *const Self,
    ) -> internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object> {
        internal_Tagged_351e1::<internal_Union_e13b5<Smi, T>, Tagged_Object>::internal_new_usize_380c7(
            Self::internal_tagged_to_full_u32_be73d(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
                TaggedImpl::<0, u32>::ptr_location_const(this as *const TaggedImpl<0, u32>),
            )),
        )
    }

    #[inline]
    pub unsafe fn internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_ba59f(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        Self::internal_Release_Store_no_write_barrier_T_e8799(this, value);
        Self::internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_45f19(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn internal_WriteBarrier_HeapObject_ptr_T_WriteBarrierMode_45f19(
        this: *mut Self,
        host: *mut HeapObject,
        value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::internal_ForProtectedPointer_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_6f74d::<T>(
            host,
            this as *mut TaggedImpl<0, u32>,
            value,
            mode,
        );
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn internal_Acquire_Load_const_2e5d3(this: *const Self) -> Tagged_9f24 {
        Tagged_9f24::internal_new_usize_dcead(Self::internal_tagged_to_full_u32_b6ae5(
            AsAtomicImpl::<i32>::Acquire_Load_const_u32(TaggedImpl::<0, u32>::ptr_location_const(
                this as *const TaggedImpl<0, u32>,
            )),
        ))
    }
}

impl SmiBitFieldMember<CallSiteInfo_Flags> {
    #[inline]
    pub unsafe fn internal_ctor_Flags_4f288(this: *mut Self, value: CallSiteInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_store_Flags_a3065(this, value);
    }

    #[inline]
    pub unsafe fn internal_load_const_5bb95(self) -> CallSiteInfo_Flags {
        CallSiteInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_a3065(this: *mut Self, value: CallSiteInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<ModuleRequest_Flags> {
    #[inline]
    pub unsafe fn internal_ctor_Flags_e42e9(this: *mut Self, value: ModuleRequest_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_store_Flags_98bc0(this, value);
    }

    #[inline]
    pub unsafe fn internal_load_const_185cb(self) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_98bc0(this: *mut Self, value: ModuleRequest_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<PropertyDescriptorObject_Flags> {
    #[inline]
    pub unsafe fn internal_ctor_Flags_ff639(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_store_Flags_1699f(this, value);
    }

    #[inline]
    pub unsafe fn internal_store_Flags_1699f(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<PrototypeInfo_Flags> {
    #[inline]
    pub unsafe fn internal_ctor_Flags_ea355(this: *mut Self, value: PrototypeInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_store_Flags_9887d(this, value);
    }

    #[inline]
    pub unsafe fn internal_load_const_13465(self) -> PrototypeInfo_Flags {
        PrototypeInfo_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_9887d(this: *mut Self, value: PrototypeInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<StackFrameInfo_Flags> {
    #[inline]
    pub unsafe fn internal_ctor_Flags_f0523(this: *mut Self, value: StackFrameInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_store_Flags_3c9b5(this, value);
    }

    #[inline]
    pub unsafe fn internal_load_const_60e3b(self) -> StackFrameInfo_Flags {
        StackFrameInfo_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_3c9b5(this: *mut Self, value: StackFrameInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<Script_Flags> {
    #[inline]
    pub unsafe fn ctor_RelaxedStoreTag(this: *mut Self, value: Script_Flags, p2: RelaxedStoreTag) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::internal_Relaxed_Store_Flags_b40c1(this, value);
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_ed492(this: *const Self) -> Script_Flags {
        Script_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_Smi::internal_Relaxed_Load_const_d857f(this as *const TaggedMember_Smi).base,
        )))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_Flags_b40c1(this: *mut Self, value: Script_Flags) {
        TaggedMember_Smi::Relaxed_Store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<DebugInfo_DebuggerHints> {
    #[inline]
    pub unsafe fn internal_load_const_1cfe8(self) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn store_DebuggerHints(this: *mut Self, value: DebugInfo_DebuggerHints) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<IrRegExpData_Bits> {
    #[inline]
    pub unsafe fn internal_load_const_ce3f3(self) -> IrRegExpData_Bits {
        IrRegExpData_Bits::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, value: IrRegExpData_Bits) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDateTimeFormat_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_330a7(self) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_4d946(this: *mut Self, value: JSDateTimeFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDisplayNames_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_32ff1(self) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_024da(this: *mut Self, value: JSDisplayNames_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDisposableStackBase_Status> {
    #[inline]
    pub unsafe fn internal_load_const_7d950(self) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn store_Status(this: *mut Self, value: JSDisposableStackBase_Status) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDurationFormat_DisplayFlags> {
    #[inline]
    pub unsafe fn internal_load_const_09f4c(self) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn store_DisplayFlags(this: *mut Self, value: JSDurationFormat_DisplayFlags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDurationFormat_StyleFlags> {
    #[inline]
    pub unsafe fn internal_load_const_fdc59(self) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn store_StyleFlags(this: *mut Self, value: JSDurationFormat_StyleFlags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSFinalizationRegistry_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_0b24f(self) -> JSFinalizationRegistry_Flags {
        JSFinalizationRegistry_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_22792(this: *mut Self, value: JSFinalizationRegistry_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSListFormat_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_b6351(self) -> JSListFormat_Flags {
        JSListFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_7d7a7(this: *mut Self, value: JSListFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSPluralRules_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_b535c(self) -> JSPluralRules_Flags {
        JSPluralRules_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_afc3f(this: *mut Self, value: JSPluralRules_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSPromise_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_7f269(self) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_782a9(this: *mut Self, value: JSPromise_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSRelativeTimeFormat_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_cc735(self) -> JSRelativeTimeFormat_Flags {
        JSRelativeTimeFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_1f64f(this: *mut Self, value: JSRelativeTimeFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegmentIterator_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_bca89(self) -> JSSegmentIterator_Flags {
        JSSegmentIterator_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_8a67f(this: *mut Self, value: JSSegmentIterator_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegmenter_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_739d8(self) -> JSSegmenter_Flags {
        JSSegmenter_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_3951c(this: *mut Self, value: JSSegmenter_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegments_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_f7163(self) -> JSSegments_Flags {
        JSSegments_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_2ba38(this: *mut Self, value: JSSegments_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<ObjectTemplateInfo_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_992f3(self) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_d4736(this: *mut Self, value: ObjectTemplateInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<SourceTextModule_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_5a523(self) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_97500(this: *mut Self, value: SourceTextModule_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<TemplateInfo_Flags> {
    #[inline]
    pub unsafe fn internal_load_const_bbad2(self) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.internal_load_const_f32e3().base,
        )))
    }

    #[inline]
    pub unsafe fn internal_store_Flags_0cd2b(this: *mut Self, value: TemplateInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<DebugInfo_Flags> {
    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_fb775(this: *const Self) -> DebugInfo_Flags {
        DebugInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_Smi::internal_Relaxed_Load_const_d857f(this as *const TaggedMember_Smi).base,
        )))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_Flags_2a399(this: *mut Self, value: DebugInfo_Flags) {
        TaggedMember_Smi::Relaxed_Store_no_write_barrier_Tagged_Smi(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl<T: Copy, const kFieldOffset: i32, CompressionScheme: Copy> TaggedField<T, kFieldOffset, CompressionScheme> {
    #[inline]
    pub unsafe fn internal_address_Tagged_HeapObject_i32_3f4f1<const N: usize>(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> usize {
        host.address().wrapping_add(N).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn internal_location_Tagged_HeapObject_i32_560d9<const N: usize>(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> *mut u32 {
        Self::internal_address_Tagged_HeapObject_i32_3f4f1::<N>(host, offset) as *mut u32
    }
}

impl<T: Copy, U: Copy> TaggedField<T, 0, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn internal_address_Tagged_HeapObject_i32_772d3(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn internal_location_Tagged_HeapObject_i32_c4e13(host: Tagged_HeapObject, offset: i32) -> *mut u32 {
        Self::internal_address_Tagged_HeapObject_i32_772d3(host, offset) as *mut u32
    }
}

impl<T: Copy, const kFieldOffset: i32> TaggedField<T, kFieldOffset, V8HeapCompressionSchemeImpl<MainCage>> {
    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_8deab(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(tagged_value)
    }

    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_bc127<const N: usize>(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        let value = *Self::internal_location_Tagged_HeapObject_i32_560d9::<N>(host, offset);
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_8deab(value),
        )
    }

    #[inline]
    pub unsafe fn store<const N: usize>(host: Tagged_HeapObject, value: internal_Tagged_c3d49<T, Tagged_HeapObject>) {
        Self::Relaxed_Store::<N>(host, value);
    }
}

impl<T: Copy> TaggedField<T, 20, ExternalCodeCompressionScheme> {
    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_3d5f5(tagged_value: u32) -> usize {
        ExternalCodeCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl<T: Copy> TaggedField<T, 0, V8HeapCompressionSchemeImpl<TrustedCage>> {
    #[inline]
    pub unsafe fn internal_tagged_to_full_u32_ae9b3(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(tagged_value)
    }

    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_68b69(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        let value = *Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset);
        internal_Tagged_c3d49::<T, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_ae9b3(value),
        )
    }
}

impl<T: Copy, const kFieldOffset: i32, U: Copy> TaggedField<T, kFieldOffset, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn internal_full_to_tagged_usize_bc9a3(value: usize) -> u32 {
        V8HeapCompressionSchemeImpl::<U>::CompressObject(value)
    }

    #[inline]
    pub unsafe fn Relaxed_Store<const N: usize>(
        host: Tagged_HeapObject,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<N>(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn internal_full_to_tagged_usize_e8ed0(value: usize) -> u32 {
        ExternalCodeCompressionScheme::CompressObject(value)
    }

    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_7400c(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::internal_location_Tagged_HeapObject_i32_560d9::<20>(host, offset);
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_3d5f5(value))
    }

    #[inline]
    pub unsafe fn Release_Store_Tagged_Object(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::Release_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<20>(host, 0),
            Self::internal_full_to_tagged_usize_e8ed0(ptr),
        );
    }
}

impl TaggedField_e74b {
    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_3da41(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject> {
        let value = *Self::internal_location_Tagged_HeapObject_i32_560d9::<20>(host, offset);
        internal_Tagged_c3d49::<InstructionStream, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_3d5f5(value),
        )
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_Tagged_HeapObject_i32_92dae(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject> {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(Self::internal_location_Tagged_HeapObject_i32_560d9::<20>(
            host, offset,
        )) as i32;
        internal_Tagged_c3d49::<InstructionStream, Tagged_HeapObject>::internal_new_usize_70aa1(
            Self::internal_tagged_to_full_u32_3d5f5(value as u32),
        )
    }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_07ce6(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset);
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_8deab(value))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_Tagged_HeapObject_i32_971e8(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> Tagged_Object {
        let value =
            AsAtomicImpl::<i32>::Relaxed_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset))
                as i32;
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_8deab(value as u32))
    }

    #[inline]
    pub unsafe fn Acquire_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value =
            AsAtomicImpl::<i32>::Acquire_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset))
                as i32;
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_8deab(value as u32))
    }

    #[inline]
    pub unsafe fn SeqCst_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value =
            AsAtomicImpl::<i32>::SeqCst_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset))
                as i32;
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_8deab(value as u32))
    }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_95f27(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset);
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_ae9b3(value))
    }
}

impl<const kFieldOffset: i32> TaggedField<Object, kFieldOffset, V8HeapCompressionSchemeImpl<MainCage>> {
    #[inline]
    pub unsafe fn internal_load_Tagged_HeapObject_i32_bd42d<const N: usize>(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> Tagged_Object {
        let value = *Self::internal_location_Tagged_HeapObject_i32_560d9::<N>(host, offset);
        Tagged_Object::new_usize(Self::internal_tagged_to_full_u32_8deab(value))
    }

    #[inline]
    pub unsafe fn store_Tagged_Object<const N: usize>(host: Tagged_HeapObject, value: Tagged_Object) {
        Self::Relaxed_Store_Tagged_Object::<N>(host, value);
    }
}

impl<T: Copy> TaggedField<Object, 0, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn store_Tagged_HeapObject_i32_Tagged_Object(
        host: Tagged_HeapObject,
        offset: i32,
        value: Tagged_Object,
    ) {
        Self::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(host, offset, value);
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
        host: Tagged_HeapObject,
        offset: i32,
        value: Tagged_Object,
    ) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn store_Tagged_HeapObject_i32_Tagged_TrustedObject(
        host: Tagged_HeapObject,
        offset: i32,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) {
        Self::Relaxed_Store_Tagged_HeapObject_i32_Tagged_TrustedObject(host, offset, value);
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_HeapObject_i32_Tagged_TrustedObject(
        host: Tagged_HeapObject,
        offset: i32,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl TaggedField_JSAny {
    #[inline]
    pub unsafe fn internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(
        host: Tagged_HeapObject,
        offset: i32,
    ) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        let value =
            AsAtomicImpl::<i32>::Relaxed_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset))
                as i32;
        internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_usize_380c7(
            Self::internal_tagged_to_full_u32_8deab(value as u32),
        )
    }
}

impl TaggedField_MapWord {
    /// Note: Use these *_Map_Word methods only when loading a MapWord from a
    /// MapField.
    #[inline]
    pub unsafe fn Relaxed_Load_Map_Word(host: Tagged_HeapObject) -> MapWord {
        let value =
            AsAtomicImpl::<i32>::Relaxed_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, 0)) as i32;
        MapWord::new(Self::internal_tagged_to_full_u32_8deab(value as u32))
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Map_Word(host: Tagged_HeapObject, value: MapWord) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn Acquire_Load_No_Unpack(host: Tagged_HeapObject, offset: i32) -> MapWord {
        let value =
            AsAtomicImpl::<i32>::Acquire_Load_u32(Self::internal_location_Tagged_HeapObject_i32_c4e13(host, offset))
                as i32;
        MapWord::new(Self::internal_tagged_to_full_u32_8deab(value as u32))
    }

    #[inline]
    pub unsafe fn Release_Store_Map_Word(host: Tagged_HeapObject, value: MapWord) {
        let ptr = value.ptr();
        AsAtomicImpl::<i32>::Release_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }

    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap(host: Tagged_HeapObject, old: MapWord, value: MapWord) -> u32 {
        let old_value = Self::internal_full_to_tagged_usize_bc9a3(old.ptr());
        let new_value = Self::internal_full_to_tagged_usize_bc9a3(value.ptr());
        let result = AsAtomicImpl::<i32>::Relaxed_CompareAndSwap_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, 0),
            old_value,
            new_value,
        );
        result
    }
}

impl TaggedField_Map {
    #[inline]
    pub unsafe fn Relaxed_Store_Map_Word_Tagged_Map(
        host: Tagged_HeapObject,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_c4e13(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(value.base.base.ptr()),
        );
    }
}

impl<const kFieldOffset: i32, T: Copy> TaggedField<Object, kFieldOffset, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Object<const N: usize>(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<N>(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl<const kFieldOffset: i32> TaggedField<Smi, kFieldOffset, V8HeapCompressionSchemeImpl<MainCage>> {
    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_Smi<const N: usize>(host: Tagged_HeapObject, value: Tagged_Smi) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::Relaxed_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<N>(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl TaggedField_Code_4_2c4d {
    #[inline]
    pub unsafe fn Release_Store_Tagged_Code(
        host: Tagged_HeapObject,
        value: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::Release_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<4>(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn Release_Store(host: Tagged_HeapObject, value: Tagged_Smi) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::Release_Store_u32(
            Self::internal_location_Tagged_HeapObject_i32_560d9::<4>(host, 0),
            Self::internal_full_to_tagged_usize_bc9a3(ptr),
        );
    }
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(
            __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).storage_.base.base,
                memory_order_relaxed,
            ),
        )
    }

    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(
            __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).storage_.base.base,
                memory_order_acquire,
            ),
        )
    }

    /// Resets the handle to kNullJSDispatchHandle. No write barrier (matches the
    /// semantics of clearing a dispatch handle on a dying object).
    #[inline]
    pub unsafe fn Relaxed_Clear(this: *mut Self) {
        __atomic_base_ForceState_0::store(&raw mut (*this).storage_.base.base, 0, memory_order_relaxed);
    }

    /// Stores a new handle and emits the JSDispatchHandle write barrier.
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).storage_.base.base,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
            memory_order_release,
        );
        WriteBarrier::ForJSDispatchHandle(host, handle, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember<T, CompressionScheme> {
    pub base: TaggedImpl<0, u32>,
    pub _of: std::marker::PhantomData<(T, CompressionScheme)>,
}

pub type TaggedMember_ArrayList = TaggedMember<ArrayList, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Boolean = TaggedMember<Boolean, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_ByteArray = TaggedMember<ByteArray, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_BytecodeArray_baf2 = TaggedMember<BytecodeArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_BytecodeWrapper = TaggedMember<BytecodeWrapper, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Cell = TaggedMember<Cell, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_ClosureFeedbackCellArray =
    TaggedMember<ClosureFeedbackCellArray, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Code_144a = TaggedMember<Code, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_Context = TaggedMember<Context, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_Duration =
    TaggedMember<CppGCManaged<Duration>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_Instant = TaggedMember<CppGCManaged<Instant>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PlainDate =
    TaggedMember<CppGCManaged<PlainDate>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PlainDateTime =
    TaggedMember<CppGCManaged<PlainDateTime>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PlainMonthDay =
    TaggedMember<CppGCManaged<PlainMonthDay>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PlainTime =
    TaggedMember<CppGCManaged<PlainTime>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PlainYearMonth =
    TaggedMember<CppGCManaged<PlainYearMonth>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_ZonedDateTime =
    TaggedMember<CppGCManaged<ZonedDateTime>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_BackingStore =
    TaggedMember<CppGCManaged<BackingStore>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_c12d = TaggedMember<CppGCManaged<DisplayNamesInternal>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_e0a6 =
    TaggedMember<CppGCManaged<IcuBreakIteratorWithText>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_PluralRulesInternal =
    TaggedMember<CppGCManaged<PluralRulesInternal>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManaged_NativeModule =
    TaggedMember<CppGCManaged<NativeModule>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_CppGCManagedBase = TaggedMember<CppGCManagedBase, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_DependentCode = TaggedMember<DependentCode, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_EnumCache = TaggedMember<EnumCache, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_FeedbackCell = TaggedMember<FeedbackCell, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_FixedArray = TaggedMember<FixedArray, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_FixedArrayBase = TaggedMember<FixedArrayBase, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Foreign = TaggedMember<Foreign, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_HeapObject = TaggedMember<HeapObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_InterceptorInfo = TaggedMember<InterceptorInfo, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_InternalizedString = TaggedMember<InternalizedString, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSArray = TaggedMember<JSArray, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSArrayBuffer = TaggedMember<JSArrayBuffer, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSFinalizationRegistry =
    TaggedMember<JSFinalizationRegistry, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSFunction = TaggedMember<JSFunction, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSGeneratorObject = TaggedMember<JSGeneratorObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSGlobalProxy = TaggedMember<JSGlobalProxy, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSObject = TaggedMember<JSObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSPromise = TaggedMember<JSPromise, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSReceiver = TaggedMember<JSReceiver, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Map = TaggedMember<Map, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Module = TaggedMember<Module, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Name = TaggedMember<Name, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_NameToIndexHashTable = TaggedMember<NameToIndexHashTable, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_NativeContext = TaggedMember<NativeContext, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Object = TaggedMember<Object, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_ObjectBoilerplateDescription =
    TaggedMember<ObjectBoilerplateDescription, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_ObjectHashTable = TaggedMember<ObjectHashTable, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_PreparseData = TaggedMember<PreparseData, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_RegExpDataWrapper = TaggedMember<RegExpDataWrapper, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Script = TaggedMember<Script, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_SharedFunctionInfo = TaggedMember<SharedFunctionInfo, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Smi = TaggedMember<Smi, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_StackTraceInfo = TaggedMember<StackTraceInfo, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_String_ = TaggedMember<String_, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_TrustedByteArray_f465 = TaggedMember<TrustedByteArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_7b52 = TaggedMember<TrustedFixedArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_TurbofanType = TaggedMember<TurbofanType, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_ArrayList_Undefined =
    TaggedMember<internal_Union_e13b5<ArrayList, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_28cd =
    TaggedMember<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_ByteArray_FixedArray =
    TaggedMember<internal_Union_e13b5<ByteArray, FixedArray>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Cell_Undefined =
    TaggedMember<internal_Union_e13b5<Cell, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_CoverageInfo_Undefined =
    TaggedMember<internal_Union_e13b5<CoverageInfo, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_DependentCode_Map =
    TaggedMember<internal_Union_e13b5<DependentCode, Map>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_DescriptorArray_WasmStruct =
    TaggedMember<internal_Union_e13b5<DescriptorArray, WasmStruct>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_07dd = TaggedMember<Union_FixedArray_BreakPoint_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_7e2d =
    TaggedMember<internal_Union_e13b5<FixedArray, NumberDictionary>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_0049 = TaggedMember<Union_FixedArray_8262, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_42ea =
    TaggedMember<internal_Union_e13b5<FunctionTemplateInfo, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_993a =
    TaggedMember<internal_Union_e13b5<FunctionTemplateRareData, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_JSArrayBuffer_Undefined =
    TaggedMember<internal_Union_e13b5<JSArrayBuffer, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_bb0e = TaggedMember<Union_JSBoundFunction_d7f0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSCallable = TaggedMember<JSCallable, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_fc43 =
    TaggedMember<internal_Union_e13b5<JSFinalizationRegistry, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_JSFunction_Smi =
    TaggedMember<internal_Union_e13b5<JSFunction, Smi>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_JSFunction_Undefined =
    TaggedMember<internal_Union_e13b5<JSFunction, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_3610 =
    TaggedMember<internal_Union_e13b5<JSModuleNamespace, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSObjectOrUndefined =
    TaggedMember<internal_Union_e13b5<JSObject, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_810b = TaggedMember<Union_JSPromise_98dd, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_JSPromise_Undefined =
    TaggedMember<internal_Union_e13b5<JSPromise, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_55dd = TaggedMember<Union_JSReceiver_Map_Tuple2_TheHole, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSPrototype =
    TaggedMember<internal_Union_e13b5<JSReceiver, Null>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_JSReceiver_Undefined =
    TaggedMember<internal_Union_e13b5<JSReceiver, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Name_Undefined =
    TaggedMember<internal_Union_e13b5<Name, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Null_Weak_Map = TaggedMember<Union_Null_Weak_Map, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Object_Hole =
    TaggedMember<internal_Union_e13b5<Object, Hole>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_3116 =
    TaggedMember<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_92bb = TaggedMember<Union_ScopeInfo_5fcd, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_ScopeInfo_Undefined =
    TaggedMember<internal_Union_e13b5<ScopeInfo, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_9752 = TaggedMember<Union_1fd9, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_SharedFunctionInfo_Script =
    TaggedMember<internal_Union_e13b5<SharedFunctionInfo, Script>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_3d82 =
    TaggedMember<internal_Union_e13b5<SharedFunctionInfo, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_AllocationSite =
    TaggedMember<internal_Union_e13b5<Smi, AllocationSite>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_ByteArray =
    TaggedMember<internal_Union_e13b5<Smi, ByteArray>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_923b =
    TaggedMember<internal_Union_e13b5<Smi, BytecodeArray>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_f77a = TaggedMember<Union_Smi_Cell_Weak_JSArrayBufferView, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_Cell =
    TaggedMember<internal_Union_e13b5<Smi, Cell>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_Code =
    TaggedMember<internal_Union_e13b5<Smi, Code>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_CppGCManagedBase =
    TaggedMember<internal_Union_e13b5<Smi, CppGCManagedBase>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_c02b = TaggedMember<Union_Smi_FixedArray_bcbc, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_FixedArray_Undefined =
    TaggedMember<Union_Smi_FixedArray_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_FixedArray =
    TaggedMember<internal_Union_e13b5<Smi, FixedArray>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_Foreign_Undefined =
    TaggedMember<Union_Smi_Foreign_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_54d2 = TaggedMember<Union_Smi_57b0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_8f8e = TaggedMember<Union_Smi_HeapNumber_66d4, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_0861 = TaggedMember<Union_Smi_HeapNumber_912c, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_086f = TaggedMember<Union_Smi_HeapNumber_0d75, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_JSAny = TaggedMember<JSAny, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_1eb5 = TaggedMember<Union_Smi_HeapNumber_BigInt_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Number =
    TaggedMember<internal_Union_e13b5<Smi, HeapNumber>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_MaybeObject = TaggedMember<MaybeObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_Hole =
    TaggedMember<internal_Union_e13b5<Smi, Hole>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_4598 = TaggedMember<Union_Smi_InterceptorInfo_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_JSObject =
    TaggedMember<internal_Union_e13b5<Smi, JSObject>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_LoadHandler =
    TaggedMember<internal_Union_e13b5<Smi, LoadHandler>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_3aa6 = TaggedMember<Union_Smi_Map_Weak_Map_07c1, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_d500 = TaggedMember<Union_Smi_79d6, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_PromiseReaction =
    TaggedMember<internal_Union_e13b5<Smi, PromiseReaction>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_SharedFunctionInfo =
    TaggedMember<internal_Union_e13b5<Smi, SharedFunctionInfo>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_String__ScopeInfo =
    TaggedMember<Union_Smi_String__ScopeInfo, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_String_ =
    TaggedMember<internal_Union_e13b5<Smi, String_>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_9463 = TaggedMember<Union_Smi_b316, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_3362 =
    TaggedMember<internal_Union_e13b5<Smi, TrustedByteArray>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_0f9b = TaggedMember<Union_Smi_5528, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_b24f =
    TaggedMember<internal_Union_e13b5<Smi, TrustedObject>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_Union_Smi_Undefined =
    TaggedMember<internal_Union_e13b5<Smi, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Smi_WeakArrayList =
    TaggedMember<internal_Union_e13b5<Smi, WeakArrayList>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_SourceTextModule_TheHole =
    TaggedMember<internal_Union_e13b5<SourceTextModule, TheHole>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_StackTraceInfo_TheHole =
    TaggedMember<internal_Union_e13b5<StackTraceInfo, TheHole>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_String__Undefined =
    TaggedMember<internal_Union_e13b5<String_, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_6f09 = TaggedMember<Union_Symbol_JSReceiver_Undefined, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_TheHole_JSObject =
    TaggedMember<internal_Union_e13b5<TheHole, JSObject>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Undefined_AccessCheckInfo =
    TaggedMember<internal_Union_e13b5<Undefined, AccessCheckInfo>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_a145 = TaggedMember<Union_Undefined_b0bf, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_8eba =
    TaggedMember<internal_Union_e13b5<Undefined, FunctionTemplateInfo>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Undefined_InterceptorInfo =
    TaggedMember<internal_Union_e13b5<Undefined, InterceptorInfo>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_Undefined_JSFunction =
    TaggedMember<internal_Union_e13b5<Undefined, JSFunction>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_43b2 = TaggedMember<Union_Undefined_7b86, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_bd01 =
    TaggedMember<internal_Union_e13b5<Undefined, ObjectTemplateInfo>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_WasmCustomMapWrapper_Null =
    TaggedMember<internal_Union_e13b5<WasmCustomMapWrapper, Null>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_2772 = TaggedMember<
    internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
    V8HeapCompressionSchemeImpl<TrustedCage>,
>;

pub type TaggedMember_Union_WeakArrayList_Undefined =
    TaggedMember<internal_Union_e13b5<WeakArrayList, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_Union_WeakCell_Undefined =
    TaggedMember<internal_Union_e13b5<WeakCell, Undefined>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_0392 =
    TaggedMember<internal_Union_e13b5<WeakFixedArray, WeakArrayList>, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_WasmCustomMap = TaggedMember<WasmCustomMap, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_WasmFuncRef = TaggedMember<WasmFuncRef, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_c9c0 = TaggedMember<WasmInternalFunction, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_WasmModuleObject = TaggedMember<WasmModuleObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_WasmStackObject = TaggedMember<WasmStackObject, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedMember_2e87 = TaggedMember<WasmSuspenderObject, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_39a5 = TaggedMember<WasmTrustedInstanceData, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMember_WeakArrayList = TaggedMember<WeakArrayList, V8HeapCompressionSchemeImpl<MainCage>>;

/// Stores a BitFieldGroup<Group, uint32_t> as a Smi. The bits must fit in
/// 31 bits. Torque uses SmiTagged<GroupName>, where GroupName extends uint31.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember<Group> {
    pub base: TaggedMember_Smi,
    pub _of: std::marker::PhantomData<Group>,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember<T, const N: usize> {
    pub storage_: [i8; N],
    pub _of: std::marker::PhantomData<T>,
}

impl UnalignedValueMember<usize, 8> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: usize) { Self::set_value(this, value); }

    #[inline]
    pub unsafe fn internal_value_const_7f954(this: *const Self) -> usize {
        ReadUnalignedValue_usize(&raw const (*this).storage_ as *const i8)
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: usize) {
        WriteUnalignedValue_i8_ptr::<usize>(&raw mut (*this).storage_ as *mut i8, value);
    }
}

impl UnalignedValueMember<Float64, 8> {
    #[inline]
    pub unsafe fn ctor_Float64(this: *mut Self, value: Float64) { Self::set_value_Float64(this, value); }

    #[inline]
    pub unsafe fn internal_value_const_e669e(this: *const Self) -> Float64 {
        ReadUnalignedValue_Float64_i8_ptr(&raw const (*this).storage_ as *const i8)
    }

    #[inline]
    pub unsafe fn set_value_Float64(this: *mut Self, value: Float64) {
        WriteUnalignedValue_Float64(&raw mut (*this).storage_ as *mut i8, value);
    }
}

impl UnalignedValueMember<HashSeed_Data, 32> {
    #[inline]
    pub unsafe fn address_const(this: *const Self) -> *const HashSeed_Data {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        &raw const (*this).storage_ as *const HashSeed_Data
    }

    #[inline]
    pub unsafe fn address(this: *mut Self) -> *mut HashSeed_Data {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        &raw mut (*this).storage_ as *mut HashSeed_Data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedDoubleMember {
    pub base: UnalignedValueMember<Float64, 8>,
}

impl UnalignedDoubleMember {
    #[inline]
    pub unsafe fn ctor_Float64(this: *mut Self, value: Float64) {
        UnalignedValueMember::<Float64, 8>::ctor_Float64(this as *mut UnalignedValueMember<Float64, 8>, value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: f64) {
        UnalignedValueMember::<Float64, 8>::ctor_Float64(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::FromMaybeNaN(value),
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 {
        Float64::get_scalar(&UnalignedValueMember::<Float64, 8>::internal_value_const_e669e(
            this as *const UnalignedValueMember<Float64, 8>,
        ))
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: f64) {
        UnalignedValueMember::<Float64, 8>::set_value_Float64(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::FromMaybeNaN(value),
        );
    }

    #[inline]
    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        UnalignedValueMember::<Float64, 8>::internal_value_const_e669e(this as *const UnalignedValueMember<Float64, 8>)
            .get_bits()
    }

    #[inline]
    pub unsafe fn set_value_as_bits(this: *mut Self, value: usize) {
        UnalignedValueMember::<Float64, 8>::set_value_Float64(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::FromBits(value),
        );
    }
}

/// JSDispatchHandleMember stores a 32-bit JSDispatchHandle as a member of a
/// HeapObject subclass. Explicit padding must be added to the containing
/// class on builds with kTaggedSize == 8.
///
/// Use HeapObject::AllocateAndInstallJSDispatchHandle() to install the handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleMember {
    pub storage_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { storage_: __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(0) }
    }
}

// OFFSET_OF_DATA_START(T) returns the offset of the FLEXIBLE_ARRAY_MEMBER of
// the class T.

/// This helper static class represents a tagged field of type T at offset
/// kFieldOffset inside some host HeapObject.
/// For full-pointer mode this type adds no overhead but when pointer
/// compression is enabled such class allows us to use proper decompression
/// function depending on the field type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField<T, const kFieldOffset: i32, CompressionScheme> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, CompressionScheme)>,
}

pub type TaggedField_ByteArray_92 = TaggedField<ByteArray, 92, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Code_4_2c4d = TaggedField<Code, 4, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_CodeWrapper_16 = TaggedField<CodeWrapper, 16, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_100 = TaggedField<FixedArray, 100, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_112 = TaggedField<FixedArray, 112, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_116 = TaggedField<FixedArray, 116, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_120 = TaggedField<FixedArray, 120, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_124 = TaggedField<FixedArray, 124, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_16 = TaggedField<FixedArray, 16, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_76 = TaggedField<FixedArray, 76, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_88 = TaggedField<FixedArray, 88, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedArray_96 = TaggedField<FixedArray, 96, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_FixedUInt32Array_20 =
    TaggedField<FixedIntegerArrayBase<u32, ByteArray>, 20, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_e74b = TaggedField<InstructionStream, 20, ExternalCodeCompressionScheme>;

pub type TaggedField_Map = TaggedField<Map, 0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Map_8 = TaggedField<Map, 8, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_MapWord = TaggedField<MapWord, 0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_NativeContext_84 = TaggedField<NativeContext, 84, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Object = TaggedField<Object, 0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Object_0_418d = TaggedField<Object, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_Object_12 = TaggedField<Object, 12, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Object_16 = TaggedField<Object, 16, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Object_20_25a8 = TaggedField<Object, 20, ExternalCodeCompressionScheme>;

pub type TaggedField_Object_20 = TaggedField<Object, 20, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Object_4_0f57 = TaggedField<Object, 4, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_Object_8_e7f9 = TaggedField<Object, 8, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_Object_80 = TaggedField<Object, 80, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_d7c5 = TaggedField<ProtectedFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_0792 = TaggedField<ProtectedWeakFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_Smi_4 = TaggedField<Smi, 4, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_Smi_8 = TaggedField<Smi, 8, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_String__12 = TaggedField<String_, 12, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_TrustedByteArray_6027 = TaggedField<TrustedByteArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_TrustedByteArray_9d67 = TaggedField<TrustedByteArray, 8, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_5da4 = TaggedField<TrustedFixedAddressArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_cdcb = TaggedField<TrustedFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_be00 =
    TaggedField<TrustedManaged<WasmDispatchTableData>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_7444 = TaggedField<TrustedManaged<NativeModule>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_TrustedObject_0_4572 = TaggedField<TrustedObject, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_192d = TaggedField<TrustedPodArray<WireBytesRef>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_JSAny = TaggedField<JSAny, 0, V8HeapCompressionSchemeImpl<MainCage>>;

pub type TaggedField_5a8d = TaggedField<WasmDispatchTable, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_8fb2 = TaggedField<WasmDispatchTableForImports, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedField_WasmInstanceObject_80 = TaggedField<WasmInstanceObject, 80, V8HeapCompressionSchemeImpl<MainCage>>;

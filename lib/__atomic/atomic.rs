//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::__atomic::memory_order::{memory_order, memory_order_seq_cst};
use crate::lib::__atomic::support::{
    __cxx_atomic_impl, __cxx_atomic_impl_WaitState, __cxx_atomic_impl_i32, __cxx_atomic_impl_usize,
};
use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_4cd1b, __Cr___cxx_atomic_base_impl_a07a1, __Cr___cxx_atomic_base_impl_fn_5cd89,
    __Cr___cxx_atomic_base_impl_fn_809fc, __cxx_atomic_compare_exchange_strong, __cxx_atomic_compare_exchange_weak,
    __cxx_atomic_exchange, __cxx_atomic_fetch_add_i32, __cxx_atomic_fetch_add_usize, __cxx_atomic_fetch_and_usize,
    __cxx_atomic_fetch_or_usize, __cxx_atomic_fetch_sub_i32, __cxx_atomic_fetch_sub_usize, __cxx_atomic_load,
    __cxx_atomic_store,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_info::CordzInfo;
use crate::opaque::NumberRangeFormatterImpl;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::thread_id::ThreadId;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::MaskedPointer;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::{DFASearchFailure, DFAStateCacheReset};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::persistent_node::PersistentNode;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_FreelistHead_3358f, __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    __Cr___cxx_atomic_base_impl_FreelistHead_a9651, __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    __Cr___cxx_atomic_base_impl_FreelistHead_f6780, __cxx_atomic_base_impl_EnumSet_Flag_u16,
    __cxx_atomic_compare_exchange_strong___cxx_atomic_base_impl_FreelistHead_ptr,
    __cxx_atomic_load___cxx_atomic_base_impl_FreelistHead_ptr,
    __cxx_atomic_store___cxx_atomic_base_impl_FreelistHead_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::vector_MemoryRange;
#[cfg(feature = "v8")]
use crate::src::base::enum_set::EnumSet;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, Isolate_EntryStackItem};
#[cfg(feature = "v8")]
use crate::src::heap::base_space::BaseSpace;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore_Flag;
#[cfg(feature = "v8")]
use crate::src::objects::descriptor_array::DescriptorArray_Flags;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::{JSArrayBufferView_Bits, JSArrayBuffer_Bits};
#[cfg(feature = "v8")]
use crate::src::objects::map::{ExtendedMap_BitsEx, Map_Bits1, Map_Bits3};
#[cfg(feature = "v8")]
use crate::src::objects::name::Name_Hash;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo_Flags;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo_Flags;
#[cfg(feature = "v8")]
use crate::src::objects::string_forwarding_table::StringForwardingTable_BlockVector;
#[cfg(feature = "v8")]
use crate::src::objects::string_table::StringTable_Data;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo_Flags;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::{
    CppHeapPointerTableEntry, CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTableEntry, ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_FreelistHead;
#[cfg(feature = "v8")]
use crate::src::sandbox::tagged_payload::TaggedPayload;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::{
    TrustedPointerTableEntry, TrustedPointerTableEntry_TrustedPointerTaggingScheme,
};
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalType, TypeCanonicalizer_CanonicalTypeVector_Segment};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::WasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_features::WasmDetectedFeatures;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_65f19<_Tp, T> {
    pub __a_: __cxx_atomic_impl<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __atomic_base_ForceState_0 = __Cr___atomic_base_65f19<u32, __Cr___cxx_atomic_base_impl_4cd1b<u32>>;

pub type __atomic_base_WaitState_0 = __Cr___atomic_base_65f19<u8, __Cr___cxx_atomic_base_impl_4cd1b<u8>>;

pub type __atomic_base_HashtablezInfo_ptr_0 =
    __Cr___atomic_base_65f19<*mut HashtablezInfo, __Cr___cxx_atomic_base_impl_4cd1b<*mut HashtablezInfo>>;

pub type __atomic_base_CordzInfo_ptr_0 =
    __Cr___atomic_base_65f19<*mut CordzInfo, __Cr___cxx_atomic_base_impl_4cd1b<*mut CordzInfo>>;

#[cfg(feature = "unittests")]
pub type __atomic_base_MaskedPointer_0 =
    __Cr___atomic_base_65f19<MaskedPointer, __Cr___cxx_atomic_base_impl_4cd1b<MaskedPointer>>;

pub type __atomic_base_bool_0 = __Cr___atomic_base_65f19<bool, __Cr___cxx_atomic_base_impl_4cd1b<bool>>;

#[cfg(feature = "redline")]
pub type __atomic_base_const_FeatureWeights_ptr_0 =
    __Cr___atomic_base_65f19<*const FeatureWeights, __Cr___cxx_atomic_base_impl_4cd1b<*const FeatureWeights>>;

pub type __atomic_base_const_u8_ptr_0 =
    __Cr___atomic_base_65f19<*const u8, __Cr___cxx_atomic_base_impl_4cd1b<*const u8>>;

#[cfg(feature = "v8")]
pub type __atomic_base_const_MachineSignature_ptr_0 = __Cr___atomic_base_65f19<
    *const Signature<MachineType>,
    __Cr___cxx_atomic_base_impl_4cd1b<*const Signature<MachineType>>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_const_CanonicalType_ptr_0 = __Cr___atomic_base_65f19<
    *const TypeCanonicalizer_CanonicalType,
    __Cr___cxx_atomic_base_impl_4cd1b<*const TypeCanonicalizer_CanonicalType>,
>;

pub type __atomic_base_const_void_ptr_0 =
    __Cr___atomic_base_65f19<*const rt::c_void, __Cr___cxx_atomic_base_impl_4cd1b<*const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __atomic_base_CompressedPointer_0 =
    __Cr___atomic_base_65f19<CompressedPointer, __Cr___cxx_atomic_base_impl_4cd1b<CompressedPointer>>;

#[cfg(feature = "v8")]
pub type __atomic_base_PersistentNode_ptr_0 =
    __Cr___atomic_base_65f19<*mut PersistentNode, __Cr___cxx_atomic_base_impl_4cd1b<*mut PersistentNode>>;

#[cfg(feature = "unittests")]
pub type __atomic_base_RawPointer_0 =
    __Cr___atomic_base_65f19<RawPointer, __Cr___cxx_atomic_base_impl_4cd1b<RawPointer>>;

pub type __atomic_base_f64_0 = __Cr___atomic_base_65f19<f64, __Cr___cxx_atomic_base_impl_4cd1b<f64>>;

pub type __atomic_base_f32_0 = __Cr___atomic_base_65f19<f32, __Cr___cxx_atomic_base_impl_4cd1b<f32>>;

pub type __atomic_base_NumberRangeFormatterImpl_ptr_0 = __Cr___atomic_base_65f19<
    *mut NumberRangeFormatterImpl,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut NumberRangeFormatterImpl>,
>;

pub type __atomic_base_i32_0 = __Cr___atomic_base_65f19<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>>;

pub type __atomic_base_isize_0 = __Cr___atomic_base_65f19<isize, __Cr___cxx_atomic_base_impl_4cd1b<isize>>;

#[cfg(feature = "unittests")]
pub type __atomic_base_State_ptr_0 =
    __Cr___atomic_base_65f19<*mut DFA_State, __Cr___cxx_atomic_base_impl_4cd1b<*mut DFA_State>>;

#[cfg(feature = "redline")]
pub type __atomic_base_Fuzzer_ptr_0 =
    __Cr___atomic_base_65f19<*mut Fuzzer, __Cr___cxx_atomic_base_impl_4cd1b<*mut Fuzzer>>;

pub type __atomic_base_i16_0 = __Cr___atomic_base_65f19<i16, __Cr___cxx_atomic_base_impl_4cd1b<i16>>;

pub type __atomic_base_i8_0 = __Cr___atomic_base_65f19<i8, __Cr___cxx_atomic_base_impl_4cd1b<i8>>;

pub type __atomic_base_atomic_i32_ptr_0 =
    __Cr___atomic_base_65f19<*mut atomic_i32, __Cr___cxx_atomic_base_impl_4cd1b<*mut atomic_i32>>;

pub type __Cr___atomic_base_fn_0_cc2b2 = __Cr___atomic_base_65f19<
    Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
    __Cr___cxx_atomic_base_impl_fn_5cd89,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_vector_MemoryRange_ptr_0 =
    __Cr___atomic_base_65f19<*mut vector_MemoryRange, __Cr___cxx_atomic_base_impl_4cd1b<*mut vector_MemoryRange>>;

pub type __atomic_base_u8_ptr_0 = __Cr___atomic_base_65f19<*mut u8, __Cr___cxx_atomic_base_impl_4cd1b<*mut u8>>;

pub type __atomic_base_usize_ptr_0 =
    __Cr___atomic_base_65f19<*mut usize, __Cr___cxx_atomic_base_impl_4cd1b<*mut usize>>;

pub type __atomic_base_usize_0 = __Cr___atomic_base_65f19<usize, __Cr___cxx_atomic_base_impl_4cd1b<usize>>;

pub type __atomic_base_u16_0 = __Cr___atomic_base_65f19<u16, __Cr___cxx_atomic_base_impl_4cd1b<u16>>;

#[cfg(feature = "unittests")]
pub type __atomic_base_MemoryRange_ptr_0 =
    __Cr___atomic_base_65f19<*mut MemoryRange, __Cr___cxx_atomic_base_impl_4cd1b<*mut MemoryRange>>;

#[cfg(feature = "v8")]
pub type __atomic_base_EnumSet_Flag_u16_0 =
    __Cr___atomic_base_65f19<EnumSet<BackingStore_Flag, u16>, __cxx_atomic_base_impl_EnumSet_Flag_u16>;

pub type __atomic_base_ThreadId_0 = __Cr___atomic_base_65f19<ThreadId, __Cr___cxx_atomic_base_impl_4cd1b<ThreadId>>;

pub type __atomic_base_TimeTicks_0 = __Cr___atomic_base_65f19<TimeTicks, __Cr___cxx_atomic_base_impl_4cd1b<TimeTicks>>;

#[cfg(feature = "v8")]
pub type __atomic_base_BaseSpace_ptr_0 =
    __Cr___atomic_base_65f19<*mut BaseSpace, __Cr___cxx_atomic_base_impl_4cd1b<*mut BaseSpace>>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Flags_0_a245a =
    __Cr___atomic_base_65f19<DescriptorArray_Flags, __Cr___cxx_atomic_base_impl_4cd1b<DescriptorArray_Flags>>;

#[cfg(feature = "v8")]
pub type __atomic_base_BitsEx_0 =
    __Cr___atomic_base_65f19<ExtendedMap_BitsEx, __Cr___cxx_atomic_base_impl_4cd1b<ExtendedMap_BitsEx>>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Flags_0_bec3c =
    __Cr___atomic_base_65f19<FunctionTemplateInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<FunctionTemplateInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __atomic_base_Isolate_ptr_0 =
    __Cr___atomic_base_65f19<*mut Isolate, __Cr___cxx_atomic_base_impl_4cd1b<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __atomic_base_EntryStackItem_ptr_0 = __Cr___atomic_base_65f19<
    *mut Isolate_EntryStackItem,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut Isolate_EntryStackItem>,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Bits_0_0f223 =
    __Cr___atomic_base_65f19<JSArrayBuffer_Bits, __Cr___cxx_atomic_base_impl_4cd1b<JSArrayBuffer_Bits>>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Bits_0_6f306 =
    __Cr___atomic_base_65f19<JSArrayBufferView_Bits, __Cr___cxx_atomic_base_impl_4cd1b<JSArrayBufferView_Bits>>;

#[cfg(feature = "v8")]
pub type __atomic_base_Bits1_0 = __Cr___atomic_base_65f19<Map_Bits1, __Cr___cxx_atomic_base_impl_4cd1b<Map_Bits1>>;

#[cfg(feature = "v8")]
pub type __atomic_base_Bits3_0 = __Cr___atomic_base_65f19<Map_Bits3, __Cr___cxx_atomic_base_impl_4cd1b<Map_Bits3>>;

#[cfg(feature = "v8")]
pub type __atomic_base_Hash_0 = __Cr___atomic_base_65f19<Name_Hash, __Cr___cxx_atomic_base_impl_4cd1b<Name_Hash>>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Flags_0_34f59 =
    __Cr___atomic_base_65f19<ScopeInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<ScopeInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_FreelistHead_0_a99c2 = __Cr___atomic_base_65f19<
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_FreelistHead_0_a5c3a = __Cr___atomic_base_65f19<
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_FreelistHead_0_f9213 = __Cr___atomic_base_65f19<
    SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_FreelistHead_0_e805e = __Cr___atomic_base_65f19<
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_FreelistHead_0_031f4 = __Cr___atomic_base_65f19<
    SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
    __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
>;

#[cfg(feature = "v8")]
pub type __Cr___atomic_base_Flags_0_f7ff6 =
    __Cr___atomic_base_65f19<SharedFunctionInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<SharedFunctionInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __atomic_base_BlockVector_ptr_0 = __Cr___atomic_base_65f19<
    *mut StringForwardingTable_BlockVector,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut StringForwardingTable_BlockVector>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_Data_ptr_0 =
    __Cr___atomic_base_65f19<*mut StringTable_Data, __Cr___cxx_atomic_base_impl_4cd1b<*mut StringTable_Data>>;

#[cfg(feature = "v8")]
pub type __atomic_base_e7bb = __Cr___atomic_base_65f19<
    TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_42d4 = __Cr___atomic_base_65f19<
    TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<
        TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    >,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_0b20 = __Cr___atomic_base_65f19<
    TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_Segment_ptr_0 = __Cr___atomic_base_65f19<
    *mut TypeCanonicalizer_CanonicalTypeVector_Segment,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut TypeCanonicalizer_CanonicalTypeVector_Segment>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_Unit_ptr_0 = __Cr___atomic_base_65f19<
    *mut ValidateFunctionsStreamingJobData_Unit,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut ValidateFunctionsStreamingJobData_Unit>,
>;

#[cfg(feature = "v8")]
pub type __atomic_base_WasmCode_ptr_0 =
    __Cr___atomic_base_65f19<*mut WasmCode, __Cr___cxx_atomic_base_impl_4cd1b<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type __atomic_base_WasmDetectedFeatures_0 =
    __Cr___atomic_base_65f19<WasmDetectedFeatures, __Cr___cxx_atomic_base_impl_4cd1b<WasmDetectedFeatures>>;

pub type __Cr___atomic_base_fn_0_d1535 =
    __Cr___atomic_base_65f19<Option<unsafe fn()>, __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn()>>>;

pub type __Cr___atomic_base_fn_0_44251 = __Cr___atomic_base_65f19<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __Cr___cxx_atomic_base_impl_fn_809fc,
>;

pub type __Cr___atomic_base_fn_0_6aba9 = __Cr___atomic_base_65f19<
    Option<unsafe fn(*const HashtablezInfo)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const HashtablezInfo)>>,
>;

pub type __Cr___atomic_base_fn_0_84556 = __Cr___atomic_base_65f19<
    Option<unsafe fn(*const i8, usize)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const i8, usize)>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___atomic_base_fn_0_a05bb = __Cr___atomic_base_65f19<
    Option<unsafe fn(*const DFASearchFailure)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const DFASearchFailure)>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___atomic_base_fn_0_25283 = __Cr___atomic_base_65f19<
    Option<unsafe fn(*const DFAStateCacheReset)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const DFAStateCacheReset)>>,
>;

pub type __atomic_base_void_ptr_0 =
    __Cr___atomic_base_65f19<*mut rt::c_void, __Cr___cxx_atomic_base_impl_4cd1b<*mut rt::c_void>>;

impl<_Tp: Copy> __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>> {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: _Tp, __m: memory_order) {
        __cxx_atomic_store::<_Tp>(&raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>, __d, __m);
    }

    #[inline]
    pub unsafe fn __Cr_load_memory_order_const_a0a8f(this: *const Self, __m: memory_order) -> _Tp {
        __cxx_atomic_load::<_Tp>(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
            __m,
        )
    }

    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: _Tp, __m: memory_order) -> _Tp {
        __cxx_atomic_exchange::<_Tp>(&raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>, __d, __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_weak_memory_order(
        this: *mut Self,
        __e: *mut _Tp,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak::<_Tp>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
            __e,
            __d,
            __s,
            __f,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_strong_memory_order(
        this: *mut Self,
        __e: *mut _Tp,
        __d: _Tp,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong::<_Tp>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
            __e,
            __d,
            __s,
            __f,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_weak(this: *mut Self, __e: *mut _Tp, __d: _Tp, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_weak::<_Tp>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut _Tp, __d: _Tp, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong::<_Tp>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn new_T(__d: _Tp) -> Self {
        Self {
            __a_: __cxx_atomic_impl::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::new(__d),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    __Cr___atomic_base_65f19<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    >
{
    #[inline]
    pub unsafe fn store_FreelistHead(this: *mut Self, __d: SegmentedTable_FreelistHead<T, N>, __m: memory_order) {
        __cxx_atomic_store___cxx_atomic_base_impl_FreelistHead_ptr::<T, N>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
            __d,
            __m,
        );
    }

    #[inline]
    pub unsafe fn __Cr_load_memory_order_const_e55e1(
        this: *const Self,
        __m: memory_order,
    ) -> SegmentedTable_FreelistHead<T, N> {
        __cxx_atomic_load___cxx_atomic_base_impl_FreelistHead_ptr::<T, N>(
            &raw mut (*(this as *mut Self)).__a_
                as *const __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
            __m,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_strong_FreelistHead_ref(
        this: *mut Self,
        __e: *mut SegmentedTable_FreelistHead<T, N>,
        __d: SegmentedTable_FreelistHead<T, N>,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong___cxx_atomic_base_impl_FreelistHead_ptr::<T, N>(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn new_FreelistHead(__d: SegmentedTable_FreelistHead<T, N>) -> Self {
        Self {
            __a_: __cxx_atomic_impl::<
                SegmentedTable_FreelistHead<T, N>,
                __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
            >::new_FreelistHead(__d),
            _of: std::marker::PhantomData,
        }
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl<T: Copy> __Cr___atomic_base_65f19<*const T, __Cr___cxx_atomic_base_impl_4cd1b<*const T>> {
    #[inline]
    pub unsafe fn __Cr_new_0febd() -> Self {
        Self {
            __a_: __cxx_atomic_impl::<*const T, __Cr___cxx_atomic_base_impl_4cd1b<*const T>>::new(std::ptr::null::<T>()),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __Cr___atomic_base_65f19<*mut T, __Cr___cxx_atomic_base_impl_4cd1b<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_new_541a5() -> Self {
        Self {
            __a_: __cxx_atomic_impl::<*mut T, __Cr___cxx_atomic_base_impl_4cd1b<*mut T>>::new(std::ptr::null_mut::<T>()),
            _of: std::marker::PhantomData,
        }
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn __Cr_new_3206b() -> Self {
        Self { __a_: __cxx_atomic_impl_i32::new(0), _of: std::marker::PhantomData }
    }
}

impl __atomic_base_WaitState_0 {
    #[inline]
    pub unsafe fn __Cr_new_7cacf() -> Self {
        Self { __a_: __cxx_atomic_impl_WaitState::new(0), _of: std::marker::PhantomData }
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn __Cr_new_be090() -> Self {
        Self { __a_: __cxx_atomic_impl_usize::new(0), _of: std::marker::PhantomData }
    }
}

// atomic<Integral>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_b8bb1<_Tp> {
    pub base: __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
}

impl __Cr___atomic_base_b8bb1<usize> {
    #[inline]
    pub unsafe fn __Cr_new_ea801() -> Self { Self { base: __atomic_base_usize_0::__Cr_new_be090() } }

    #[inline]
    pub unsafe fn fetch_add_usize(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_add_usize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_sub_usize(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_sub_usize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_and_usize(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_and_usize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_or_usize(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_or_usize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
            __op,
            __m,
        )
    }
}

impl<_Tp: Copy> __Cr___atomic_base_b8bb1<_Tp> {
    #[inline]
    pub unsafe fn new_T(__d: _Tp) -> Self {
        Self { base: __Cr___atomic_base_65f19::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::new_T(__d) }
    }
}

impl __Cr___atomic_base_b8bb1<i32> {
    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: i32, __m: memory_order) -> i32 {
        __cxx_atomic_fetch_add_i32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<i32>, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: i32, __m: memory_order) -> i32 {
        __cxx_atomic_fetch_sub_i32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<i32>, __op, __m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_d82f7<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type atomic_i32 = __Cr_atomic_d82f7<i32, __Cr___atomic_base_b8bb1<i32>>;

pub type atomic_isize = __Cr_atomic_d82f7<isize, __Cr___atomic_base_b8bb1<isize>>;

pub type atomic_i16 = __Cr_atomic_d82f7<i16, __Cr___atomic_base_b8bb1<i16>>;

pub type atomic_i8 = __Cr_atomic_d82f7<i8, __Cr___atomic_base_b8bb1<i8>>;

pub type atomic_u16 = __Cr_atomic_d82f7<u16, __Cr___atomic_base_b8bb1<u16>>;

#[cfg(feature = "v8")]
pub type atomic_EnumSet_Flag_u16 = __Cr_atomic_d82f7<EnumSet<BackingStore_Flag, u16>, __atomic_base_EnumSet_Flag_u16_0>;

#[cfg(feature = "v8")]
pub type __Cr_atomic_FreelistHead_6f2f9 = __Cr_atomic_d82f7<
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __Cr___atomic_base_FreelistHead_0_a99c2,
>;

#[cfg(feature = "v8")]
pub type __Cr_atomic_FreelistHead_0e9c1 = __Cr_atomic_d82f7<
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    __Cr___atomic_base_FreelistHead_0_a5c3a,
>;

#[cfg(feature = "v8")]
pub type __Cr_atomic_FreelistHead_5eed6 =
    __Cr_atomic_d82f7<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>, __Cr___atomic_base_FreelistHead_0_f9213>;

#[cfg(feature = "v8")]
pub type __Cr_atomic_FreelistHead_8cadf = __Cr_atomic_d82f7<
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    __Cr___atomic_base_FreelistHead_0_e805e,
>;

#[cfg(feature = "v8")]
pub type __Cr_atomic_FreelistHead_69598 = __Cr_atomic_d82f7<
    SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
    __Cr___atomic_base_FreelistHead_0_031f4,
>;

#[cfg(feature = "v8")]
pub type atomic_e0bc = __Cr_atomic_d82f7<
    TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>,
    __atomic_base_e7bb,
>;

#[cfg(feature = "v8")]
pub type atomic_26d2 = __Cr_atomic_d82f7<
    TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    __atomic_base_42d4,
>;

#[cfg(feature = "v8")]
pub type atomic_c8a1 =
    __Cr_atomic_d82f7<TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme>, __atomic_base_0b20>;

impl __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>> {
    #[inline]
    pub unsafe fn __Cr_new_7b0b1() -> Self {
        Self { base: __Cr___atomic_base_b8bb1::<usize>::__Cr_new_ea801(), _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy> __Cr_atomic_d82f7<_Tp, __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>> {
    #[inline]
    pub unsafe fn __Cr_new_T_e4ee5(__d: _Tp) -> Self {
        Self {
            base: __Cr___atomic_base_65f19::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::new_T(__d),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp: Copy> __Cr_atomic_d82f7<_Tp, __Cr___atomic_base_b8bb1<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_T_c444d(__d: _Tp) -> Self {
        Self { base: __Cr___atomic_base_b8bb1::<_Tp>::new_T(__d), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    __Cr_atomic_d82f7<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___atomic_base_65f19<
            SegmentedTable_FreelistHead<T, N>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_FreelistHead(__d: SegmentedTable_FreelistHead<T, N>) -> Self {
        Self {
            base: __Cr___atomic_base_65f19::<
                SegmentedTable_FreelistHead<T, N>,
                __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
            >::new_FreelistHead(__d),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp: Copy, T: Copy> __Cr_atomic_d82f7<_Tp, T> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: _Tp) -> _Tp {
        __Cr___atomic_base_65f19::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::store(
            this as *mut __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

// atomic<T*>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_d8969<_Tp> {
    pub base: __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
}

pub type __Cr_atomic_fn_1879e = __Cr_atomic_d8969<
    Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
>;

pub type __Cr_atomic_fn_b6e7c = __Cr_atomic_d8969<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>;

impl<T: Copy> __Cr_atomic_d8969<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_6b459() -> Self {
        Self {
            base: __Cr___atomic_base_65f19::<*const T, __Cr___cxx_atomic_base_impl_4cd1b<*const T>>::__Cr_new_0febd(),
        }
    }
}

impl<T: Copy> __Cr_atomic_d8969<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_4d469() -> Self {
        Self { base: __Cr___atomic_base_65f19::<*mut T, __Cr___cxx_atomic_base_impl_4cd1b<*mut T>>::__Cr_new_541a5() }
    }
}

impl<_Tp: Copy> __Cr_atomic_d8969<_Tp> {
    #[inline]
    pub unsafe fn new_T(__d: _Tp) -> Self {
        Self { base: __Cr___atomic_base_65f19::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::new_T(__d) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: _Tp) -> _Tp {
        __Cr___atomic_base_65f19::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>::store(
            this as *mut __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
            __d,
            memory_order_seq_cst,
        );
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_93441<_Tp> {
    pub base: __Cr___atomic_base_65f19<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>>,
}

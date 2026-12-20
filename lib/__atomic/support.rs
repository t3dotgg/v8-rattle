//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_4cd1b, __Cr___cxx_atomic_base_impl_a07a1, __Cr___cxx_atomic_base_impl_fn_5cd89,
    __Cr___cxx_atomic_base_impl_fn_809fc,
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
pub struct __cxx_atomic_impl<_Tp, _Base> {
    pub base: _Base,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __cxx_atomic_impl_ForceState = __cxx_atomic_impl<u32, __Cr___cxx_atomic_base_impl_4cd1b<u32>>;

pub type __cxx_atomic_impl_WaitState = __cxx_atomic_impl<u8, __Cr___cxx_atomic_base_impl_4cd1b<u8>>;

pub type __cxx_atomic_impl_HashtablezInfo_ptr =
    __cxx_atomic_impl<*mut HashtablezInfo, __Cr___cxx_atomic_base_impl_4cd1b<*mut HashtablezInfo>>;

pub type __cxx_atomic_impl_CordzInfo_ptr =
    __cxx_atomic_impl<*mut CordzInfo, __Cr___cxx_atomic_base_impl_4cd1b<*mut CordzInfo>>;

#[cfg(feature = "unittests")]
pub type __cxx_atomic_impl_MaskedPointer =
    __cxx_atomic_impl<MaskedPointer, __Cr___cxx_atomic_base_impl_4cd1b<MaskedPointer>>;

pub type __cxx_atomic_impl_bool = __cxx_atomic_impl<bool, __Cr___cxx_atomic_base_impl_4cd1b<bool>>;

#[cfg(feature = "redline")]
pub type __cxx_atomic_impl_const_FeatureWeights_ptr =
    __cxx_atomic_impl<*const FeatureWeights, __Cr___cxx_atomic_base_impl_4cd1b<*const FeatureWeights>>;

pub type __cxx_atomic_impl_const_u8_ptr = __cxx_atomic_impl<*const u8, __Cr___cxx_atomic_base_impl_4cd1b<*const u8>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_const_MachineSignature_ptr =
    __cxx_atomic_impl<*const Signature<MachineType>, __Cr___cxx_atomic_base_impl_4cd1b<*const Signature<MachineType>>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_const_CanonicalType_ptr = __cxx_atomic_impl<
    *const TypeCanonicalizer_CanonicalType,
    __Cr___cxx_atomic_base_impl_4cd1b<*const TypeCanonicalizer_CanonicalType>,
>;

pub type __cxx_atomic_impl_const_void_ptr =
    __cxx_atomic_impl<*const rt::c_void, __Cr___cxx_atomic_base_impl_4cd1b<*const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __cxx_atomic_impl_CompressedPointer =
    __cxx_atomic_impl<CompressedPointer, __Cr___cxx_atomic_base_impl_4cd1b<CompressedPointer>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_PersistentNode_ptr =
    __cxx_atomic_impl<*mut PersistentNode, __Cr___cxx_atomic_base_impl_4cd1b<*mut PersistentNode>>;

#[cfg(feature = "unittests")]
pub type __cxx_atomic_impl_RawPointer = __cxx_atomic_impl<RawPointer, __Cr___cxx_atomic_base_impl_4cd1b<RawPointer>>;

pub type __cxx_atomic_impl_f64 = __cxx_atomic_impl<f64, __Cr___cxx_atomic_base_impl_4cd1b<f64>>;

pub type __cxx_atomic_impl_f32 = __cxx_atomic_impl<f32, __Cr___cxx_atomic_base_impl_4cd1b<f32>>;

pub type __cxx_atomic_impl_NumberRangeFormatterImpl_ptr =
    __cxx_atomic_impl<*mut NumberRangeFormatterImpl, __Cr___cxx_atomic_base_impl_4cd1b<*mut NumberRangeFormatterImpl>>;

pub type __cxx_atomic_impl_i32 = __cxx_atomic_impl<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>>;

pub type __cxx_atomic_impl_isize = __cxx_atomic_impl<isize, __Cr___cxx_atomic_base_impl_4cd1b<isize>>;

#[cfg(feature = "unittests")]
pub type __cxx_atomic_impl_State_ptr =
    __cxx_atomic_impl<*mut DFA_State, __Cr___cxx_atomic_base_impl_4cd1b<*mut DFA_State>>;

#[cfg(feature = "redline")]
pub type __cxx_atomic_impl_Fuzzer_ptr = __cxx_atomic_impl<*mut Fuzzer, __Cr___cxx_atomic_base_impl_4cd1b<*mut Fuzzer>>;

pub type __cxx_atomic_impl_i16 = __cxx_atomic_impl<i16, __Cr___cxx_atomic_base_impl_4cd1b<i16>>;

pub type __cxx_atomic_impl_i8 = __cxx_atomic_impl<i8, __Cr___cxx_atomic_base_impl_4cd1b<i8>>;

pub type __cxx_atomic_impl_atomic_i32_ptr =
    __cxx_atomic_impl<*mut atomic_i32, __Cr___cxx_atomic_base_impl_4cd1b<*mut atomic_i32>>;

pub type __Cr___cxx_atomic_impl_fn_634f4 = __cxx_atomic_impl<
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
pub type __cxx_atomic_impl_vector_MemoryRange_ptr =
    __cxx_atomic_impl<*mut vector_MemoryRange, __Cr___cxx_atomic_base_impl_4cd1b<*mut vector_MemoryRange>>;

pub type __cxx_atomic_impl_u8_ptr = __cxx_atomic_impl<*mut u8, __Cr___cxx_atomic_base_impl_4cd1b<*mut u8>>;

pub type __cxx_atomic_impl_usize_ptr = __cxx_atomic_impl<*mut usize, __Cr___cxx_atomic_base_impl_4cd1b<*mut usize>>;

pub type __cxx_atomic_impl_usize = __cxx_atomic_impl<usize, __Cr___cxx_atomic_base_impl_4cd1b<usize>>;

pub type __cxx_atomic_impl_u16 = __cxx_atomic_impl<u16, __Cr___cxx_atomic_base_impl_4cd1b<u16>>;

#[cfg(feature = "unittests")]
pub type __cxx_atomic_impl_MemoryRange_ptr =
    __cxx_atomic_impl<*mut MemoryRange, __Cr___cxx_atomic_base_impl_4cd1b<*mut MemoryRange>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_EnumSet_Flag_u16 =
    __cxx_atomic_impl<EnumSet<BackingStore_Flag, u16>, __cxx_atomic_base_impl_EnumSet_Flag_u16>;

pub type __cxx_atomic_impl_ThreadId = __cxx_atomic_impl<ThreadId, __Cr___cxx_atomic_base_impl_4cd1b<ThreadId>>;

pub type __cxx_atomic_impl_TimeTicks = __cxx_atomic_impl<TimeTicks, __Cr___cxx_atomic_base_impl_4cd1b<TimeTicks>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_BaseSpace_ptr =
    __cxx_atomic_impl<*mut BaseSpace, __Cr___cxx_atomic_base_impl_4cd1b<*mut BaseSpace>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Flags_f62a7 =
    __cxx_atomic_impl<DescriptorArray_Flags, __Cr___cxx_atomic_base_impl_4cd1b<DescriptorArray_Flags>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_BitsEx =
    __cxx_atomic_impl<ExtendedMap_BitsEx, __Cr___cxx_atomic_base_impl_4cd1b<ExtendedMap_BitsEx>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Flags_d3d98 =
    __cxx_atomic_impl<FunctionTemplateInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<FunctionTemplateInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Isolate_ptr =
    __cxx_atomic_impl<*mut Isolate, __Cr___cxx_atomic_base_impl_4cd1b<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_EntryStackItem_ptr =
    __cxx_atomic_impl<*mut Isolate_EntryStackItem, __Cr___cxx_atomic_base_impl_4cd1b<*mut Isolate_EntryStackItem>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Bits_7c85e =
    __cxx_atomic_impl<JSArrayBuffer_Bits, __Cr___cxx_atomic_base_impl_4cd1b<JSArrayBuffer_Bits>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Bits_379de =
    __cxx_atomic_impl<JSArrayBufferView_Bits, __Cr___cxx_atomic_base_impl_4cd1b<JSArrayBufferView_Bits>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Bits1 = __cxx_atomic_impl<Map_Bits1, __Cr___cxx_atomic_base_impl_4cd1b<Map_Bits1>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Bits3 = __cxx_atomic_impl<Map_Bits3, __Cr___cxx_atomic_base_impl_4cd1b<Map_Bits3>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Hash = __cxx_atomic_impl<Name_Hash, __Cr___cxx_atomic_base_impl_4cd1b<Name_Hash>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Flags_65e9a =
    __cxx_atomic_impl<ScopeInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<ScopeInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_FreelistHead_56f30 = __cxx_atomic_impl<
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_FreelistHead_29645 = __cxx_atomic_impl<
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_FreelistHead_f80d0 = __cxx_atomic_impl<
    SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
    __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_FreelistHead_f56fc = __cxx_atomic_impl<
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_FreelistHead_77c8a = __cxx_atomic_impl<
    SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
    __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_impl_Flags_2cf3f =
    __cxx_atomic_impl<SharedFunctionInfo_Flags, __Cr___cxx_atomic_base_impl_4cd1b<SharedFunctionInfo_Flags>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_BlockVector_ptr = __cxx_atomic_impl<
    *mut StringForwardingTable_BlockVector,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut StringForwardingTable_BlockVector>,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Data_ptr =
    __cxx_atomic_impl<*mut StringTable_Data, __Cr___cxx_atomic_base_impl_4cd1b<*mut StringTable_Data>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_daa3 = __cxx_atomic_impl<
    TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_bc46 = __cxx_atomic_impl<
    TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<
        TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    >,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_78c6 = __cxx_atomic_impl<
    TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme>>,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Segment_ptr = __cxx_atomic_impl<
    *mut TypeCanonicalizer_CanonicalTypeVector_Segment,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut TypeCanonicalizer_CanonicalTypeVector_Segment>,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_Unit_ptr = __cxx_atomic_impl<
    *mut ValidateFunctionsStreamingJobData_Unit,
    __Cr___cxx_atomic_base_impl_4cd1b<*mut ValidateFunctionsStreamingJobData_Unit>,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_WasmCode_ptr =
    __cxx_atomic_impl<*mut WasmCode, __Cr___cxx_atomic_base_impl_4cd1b<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_impl_WasmDetectedFeatures =
    __cxx_atomic_impl<WasmDetectedFeatures, __Cr___cxx_atomic_base_impl_4cd1b<WasmDetectedFeatures>>;

pub type __Cr___cxx_atomic_impl_fn_00102 =
    __cxx_atomic_impl<Option<unsafe fn()>, __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn()>>>;

pub type __Cr___cxx_atomic_impl_fn_c0861 = __cxx_atomic_impl<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __Cr___cxx_atomic_base_impl_fn_809fc,
>;

pub type __Cr___cxx_atomic_impl_fn_51b4b = __cxx_atomic_impl<
    Option<unsafe fn(*const HashtablezInfo)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const HashtablezInfo)>>,
>;

pub type __Cr___cxx_atomic_impl_fn_acf02 = __cxx_atomic_impl<
    Option<unsafe fn(*const i8, usize)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const i8, usize)>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___cxx_atomic_impl_fn_df2fd = __cxx_atomic_impl<
    Option<unsafe fn(*const DFASearchFailure)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const DFASearchFailure)>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___cxx_atomic_impl_fn_df35f = __cxx_atomic_impl<
    Option<unsafe fn(*const DFAStateCacheReset)>,
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const DFAStateCacheReset)>>,
>;

pub type __cxx_atomic_impl_void_ptr =
    __cxx_atomic_impl<*mut rt::c_void, __Cr___cxx_atomic_base_impl_4cd1b<*mut rt::c_void>>;

impl<_Tp: Copy> __cxx_atomic_impl<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self {
        Self { base: __Cr___cxx_atomic_base_impl_4cd1b::<_Tp>::new(__value), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    __cxx_atomic_impl<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    >
{
    #[inline]
    pub unsafe fn new_FreelistHead(__value: SegmentedTable_FreelistHead<T, N>) -> Self {
        Self {
            base: __Cr___cxx_atomic_base_impl_a07a1::<SegmentedTable_FreelistHead<T, N>>::new(__value),
            _of: std::marker::PhantomData,
        }
    }
}

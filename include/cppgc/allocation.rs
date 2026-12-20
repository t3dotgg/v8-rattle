// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::internal::api_constants::{kFullyConstructedBitFieldOffsetFromPayload, kFullyConstructedBitMask};
use crate::include::cppgc::internal::gc_info::{
    GCInfoTrait_ChannelWrapper, GCInfoTrait_CommandLineAPIData, GCInfoTrait_CppGCManagedWrapper, GCInfoTrait_Data,
    GCInfoTrait_EmbedderDataSlotWrapper, GCInfoTrait_ExternalStringResourceWrapper, GCInfoTrait_GCedBuffer,
    GCInfoTrait_MicrotaskQueue, GCInfoTrait_TaskInfo, GCInfoTrait_V8Console, GCInfoTrait_WasmMemoryMapDescriptor,
};
use crate::include::v8_inspector::V8Inspector_Channel;
use crate::include::v8_internal::{ExternalPointerTag, ManagedTypeId};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Object;
use crate::lib::__atomic::atomic_ref::atomic_ref_u16;
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_release};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, shared_ptr_CodeCacheForTesting, shared_ptr_DisplayNamesInternal,
    shared_ptr_Duration, shared_ptr_IcuBreakIteratorWithText, shared_ptr_Instant, shared_ptr_NativeModule,
    shared_ptr_PlainDate, shared_ptr_PlainDateTime, shared_ptr_PlainMonthDay, shared_ptr_PlainTime,
    shared_ptr_PlainYearMonth, shared_ptr_PluralRulesInternal, shared_ptr_WasmStreaming, shared_ptr_ZonedDateTime,
    shared_ptr_bool,
};
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::inspector::v8_inspector_impl::{ChannelWrapper, V8InspectorImpl};
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::{WasmMemoryMapDescriptor, WasmMemoryMapDescriptor_FdOwnership};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal {
    #[inline]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        // See api_constants for an explanation of the constants.
        let atomic_mutable_bitfield = atomic_ref_u16::new(
            (payload as *const u8).offset((kFullyConstructedBitFieldOffsetFromPayload as isize).wrapping_neg())
                as *mut u16,
        );
        // It's safe to split use load+store here (instead of a read-modify-write
        // operation), since it's guaranteed that this 16-bit bitfield is only
        // modified by a single thread. This is cheaper in terms of code bloat (on
        // ARM) and performance.
        let mut value: u16 = atomic_mutable_bitfield.base.load(memory_order_relaxed);
        value |= kFullyConstructedBitMask;
        atomic_mutable_bitfield.base.store(value, memory_order_release);
    }
}

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedBuffer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CppGCManagedWrapper_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_EmbedderDataSlotWrapper_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ba5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_MicrotaskQueue_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_WasmMemoryMapDescriptor_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ChannelWrapper_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_TaskInfo_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_V8Console_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CommandLineAPIData_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Data_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedBuffer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedBuffer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CppGCManagedWrapper_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CppGCManagedWrapper::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_EmbedderDataSlotWrapper_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EmbedderDataSlotWrapper::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ba5a {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ExternalStringResourceWrapper::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_MicrotaskQueue_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_MicrotaskQueue::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_WasmMemoryMapDescriptor_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WasmMemoryMapDescriptor::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ChannelWrapper_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ChannelWrapper::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_TaskInfo_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TaskInfo::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_V8Console_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_V8Console::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CommandLineAPIData_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CommandLineAPIData::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Data_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Data::Index())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_MixinTag {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal {
    pub const kMixinTag: MakeGarbageCollectedTraitInternal_MixinTag =
        MakeGarbageCollectedTraitInternal_MixinTag { _empty: 0 };
}

// *
// Base trait that provides utilities for advancers users that have custom
// allocation needs (e.g., overriding size). It's expected that users override
// MakeGarbageCollectedTrait (see below) and inherit from
// MakeGarbageCollectedTraitBase and make use of the low-level primitives
// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EmbedderDataSlotWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CommandLineAPIData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Data {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_V8Console {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_GCedBuffer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedBuffer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CppGCManagedWrapper {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CppGCManagedWrapper_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EmbedderDataSlotWrapper {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_EmbedderDataSlotWrapper_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ExternalStringResourceWrapper {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ba5a::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_MicrotaskQueue {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_MicrotaskQueue_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_WasmMemoryMapDescriptor_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ChannelWrapper {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ChannelWrapper_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TaskInfo {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_TaskInfo_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CommandLineAPIData {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CommandLineAPIData_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Data {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Data_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_V8Console {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_V8Console_void_8_1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedBuffer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CppGCManagedWrapper {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EmbedderDataSlotWrapper {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ExternalStringResourceWrapper {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_MicrotaskQueue {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ChannelWrapper {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_TaskInfo {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CommandLineAPIData {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Data {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_V8Console {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

// *
// Passed to MakeGarbageCollected to specify how many bytes should be appended
// to the allocated object.
//
// Example:
// \code
// class InlinedArray final : public GarbageCollected<InlinedArray> {
// public:
//  explicit InlinedArray(size_t bytes) : size(bytes), byte_array(this + 1) {}
//  void Trace(Visitor*) const {}
//
//  size_t size;
//  char* byte_array;
// };
//
// auto* inlined_array = MakeGarbageCollected<InlinedArray(
//   GetAllocationHandle(), AdditionalBytes(4), 4);
// for (size_t i = 0; i < 4; i++) {
//  Process(inlined_array->byte_array[i]);
// }
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdditionalBytes {
    pub value: u32,
}

impl AdditionalBytes {
    #[inline]
    pub unsafe fn new(bytes: u32) -> Self { Self { value: bytes } }
}

// *
// Default trait class that specifies how to construct an object of type T.
// Advanced users may override how an object is constructed using the utilities
// that are provided through MakeGarbageCollectedTraitBase.
//
// Any trait overriding construction must
// - allocate through `MakeGarbageCollectedTraitBase<T>::Allocate`;
// - mark the object as fully constructed using
//  `MakeGarbageCollectedTraitBase<T>::MarkObjectAsFullyConstructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EmbedderDataSlotWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CommandLineAPIData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Data {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_V8Console {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn Call_216a(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_Duration,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_c765(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_Instant,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_d0e2(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PlainDate,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_c309(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PlainDateTime,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_59ba(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PlainMonthDay,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_830a(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PlainTime,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_d282(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PlainYearMonth,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_46bd(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_ZonedDateTime,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_2469(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_WasmStreaming,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_7d8d(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_CodeCacheForTesting,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_c756(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_157a(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_DisplayNamesInternal,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_7bc3(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_IcuBreakIteratorWithText,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_9700(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_PluralRulesInternal,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_f2a5(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_NativeModule,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn Call_void_ptr_ref_3b92(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut ExternalPointerTag,
    ) -> *mut EmbedderDataSlotWrapper {
        let memory = MakeGarbageCollectedTraitBase_EmbedderDataSlotWrapper::Allocate(
            handle,
            size_of::<EmbedderDataSlotWrapper>(),
        );
        let object: *mut EmbedderDataSlotWrapper =
            rt::new_at(memory as *mut EmbedderDataSlotWrapper, EmbedderDataSlotWrapper::new(*args, *args_3));
        MakeGarbageCollectedTraitBase_EmbedderDataSlotWrapper::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ExternalStringResourceWrapper {
        let memory = MakeGarbageCollectedTraitBase_ExternalStringResourceWrapper::Allocate(
            handle,
            size_of::<ExternalStringResourceWrapper>(),
        );
        let object: *mut ExternalStringResourceWrapper =
            rt::new_at(memory as *mut ExternalStringResourceWrapper, ExternalStringResourceWrapper::new());
        MakeGarbageCollectedTraitBase_ExternalStringResourceWrapper::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_MicrotaskQueue {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut MicrotaskQueue {
        let memory = MakeGarbageCollectedTraitBase_MicrotaskQueue::Allocate(handle, size_of::<MicrotaskQueue>());
        let object: *mut MicrotaskQueue = memory as *mut MicrotaskQueue;
        MicrotaskQueue::ctor(object);
        MakeGarbageCollectedTraitBase_MicrotaskQueue::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WasmMemoryMapDescriptor {
    #[inline]
    pub unsafe fn Call_i32_ref_e68e(
        handle: *mut AllocationHandle,
        args: *mut i32,
        args_3: *mut usize,
        args_4: *mut WasmMemoryMapDescriptor_FdOwnership,
    ) -> *mut WasmMemoryMapDescriptor {
        let memory = MakeGarbageCollectedTraitBase_WasmMemoryMapDescriptor::Allocate(
            handle,
            size_of::<WasmMemoryMapDescriptor>(),
        );
        let object: *mut WasmMemoryMapDescriptor = memory as *mut WasmMemoryMapDescriptor;
        WasmMemoryMapDescriptor::ctor(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase_WasmMemoryMapDescriptor::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_ChannelWrapper {
    #[inline]
    pub unsafe fn Call_Channel_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut V8Inspector_Channel,
    ) -> *mut ChannelWrapper {
        let memory = MakeGarbageCollectedTraitBase_ChannelWrapper::Allocate(handle, size_of::<ChannelWrapper>());
        let object: *mut ChannelWrapper = rt::new_at(memory as *mut ChannelWrapper, ChannelWrapper::new(*args));
        MakeGarbageCollectedTraitBase_ChannelWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_TaskInfo {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_V8Console_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut *mut V8Console,
    ) -> *mut TaskInfo {
        let memory = MakeGarbageCollectedTraitBase_TaskInfo::Allocate(handle, size_of::<TaskInfo>());
        let object: *mut TaskInfo = memory as *mut TaskInfo;
        TaskInfo::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_TaskInfo::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CommandLineAPIData {
    #[inline]
    pub unsafe fn Call_V8Console_ptr_i32_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut V8Console,
        args_3: *mut i32,
    ) -> *mut V8Console_CommandLineAPIData {
        let memory = MakeGarbageCollectedTraitBase_CommandLineAPIData::Allocate(
            handle,
            size_of::<V8Console_CommandLineAPIData>(),
        );
        let object: *mut V8Console_CommandLineAPIData = memory as *mut V8Console_CommandLineAPIData;
        V8Console_CommandLineAPIData::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_CommandLineAPIData::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Data {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Object,
    ) -> *mut V8Console_CommandLineAPIScope_Data {
        let memory =
            MakeGarbageCollectedTraitBase_Data::Allocate(handle, size_of::<V8Console_CommandLineAPIScope_Data>());
        let object: *mut V8Console_CommandLineAPIScope_Data = memory as *mut V8Console_CommandLineAPIScope_Data;
        V8Console_CommandLineAPIScope_Data::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_Data::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_V8Console {
    #[inline]
    pub unsafe fn Call_V8InspectorImpl_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut V8InspectorImpl,
    ) -> *mut V8Console {
        let memory = MakeGarbageCollectedTraitBase_V8Console::Allocate(handle, size_of::<V8Console>());
        let object: *mut V8Console = memory as *mut V8Console;
        V8Console::ctor(object, *args);
        MakeGarbageCollectedTraitBase_V8Console::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedBuffer {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut GCedBuffer {
        let size_to_allocate: usize = size_of::<GCedBuffer>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase_GCedBuffer::Allocate(handle, size_to_allocate);
        let object = memory as *mut GCedBuffer;
        MakeGarbageCollectedTraitBase_GCedBuffer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected.
//
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_fc67(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_Duration,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_216a(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_3b2b(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_Instant,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_c765(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_580e(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PlainDate,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_d0e2(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_07ec(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PlainDateTime,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_c309(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4abc(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PlainMonthDay,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_59ba(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_1e8b(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PlainTime,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_830a(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_e1a6(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PlainYearMonth,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_d282(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4883(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_ZonedDateTime,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_46bd(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_1915(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_WasmStreaming,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_2469(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f5b4(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_CodeCacheForTesting,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_7d8d(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_564e(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_c756(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_d8dd(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_DisplayNamesInternal,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_157a(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8617(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_IcuBreakIteratorWithText,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_7bc3(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_b262(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_PluralRulesInternal,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_9700(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_7b16(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_NativeModule,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_f2a5(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_3b84(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut ExternalPointerTag,
) -> *mut EmbedderDataSlotWrapper {
    let object = MakeGarbageCollectedTrait_EmbedderDataSlotWrapper::Call_void_ptr_ref_3b92(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalStringResourceWrapper(
    handle: *mut AllocationHandle,
) -> *mut ExternalStringResourceWrapper {
    let object = MakeGarbageCollectedTrait_ExternalStringResourceWrapper::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MicrotaskQueue(handle: *mut AllocationHandle) -> *mut MicrotaskQueue {
    let object = MakeGarbageCollectedTrait_MicrotaskQueue::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_a4fe(
    handle: *mut AllocationHandle,
    args: *mut i32,
    args_3: *mut usize,
    args_4: *mut WasmMemoryMapDescriptor_FdOwnership,
) -> *mut WasmMemoryMapDescriptor {
    let object = MakeGarbageCollectedTrait_WasmMemoryMapDescriptor::Call_i32_ref_e68e(handle, args, args_3, args_4);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ChannelWrapper_Channel_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut V8Inspector_Channel,
) -> *mut ChannelWrapper {
    let object = MakeGarbageCollectedTrait_ChannelWrapper::Call_Channel_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TaskInfo_52ad(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut *mut V8Console,
) -> *mut TaskInfo {
    let object = MakeGarbageCollectedTrait_TaskInfo::Call_Isolate_ptr_ref_V8Console_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_V8Console_V8InspectorImpl_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut V8InspectorImpl,
) -> *mut V8Console {
    let object = MakeGarbageCollectedTrait_V8Console::Call_V8InspectorImpl_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_026d(
    handle: *mut AllocationHandle,
    args: *mut *mut V8Console,
    args_3: *mut i32,
) -> *mut V8Console_CommandLineAPIData {
    let object = MakeGarbageCollectedTrait_CommandLineAPIData::Call_V8Console_ptr_i32_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Data_02d5(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Object,
) -> *mut V8Console_CommandLineAPIScope_Data {
    let object = MakeGarbageCollectedTrait_Data::Call_Isolate_ptr_ref_Local_Object_ref(handle, args, args_3);
    object
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected. Created objects will have additional bytes appended to
// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
//
// \param additional_bytes Denotes how many bytes to append to T.
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedBuffer(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut GCedBuffer {
    let object = MakeGarbageCollectedTrait_GCedBuffer::Call(handle, additional_bytes);
    object
}

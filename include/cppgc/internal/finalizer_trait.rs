// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{TaskInfo, TaskInfo_vtable};
use crate::src::inspector::v8_inspector_impl::{ChannelWrapper, ChannelWrapper_vtable};
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CppGCManagedWrapper_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ExternalStringResourceWrapper_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_MicrotaskQueue_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_WasmMemoryMapDescriptor_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ChannelWrapper_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TaskInfo_1 {
    pub _empty: u8,
}

// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CppGCManagedWrapper_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ExternalStringResourceWrapper_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_MicrotaskQueue_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_WasmMemoryMapDescriptor_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ChannelWrapper_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TaskInfo_1_Destructor {
    pub _empty: u8,
}

impl FinalizerTraitImpl_CppGCManagedWrapper_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CppGCManagedWrapper::dtor(obj as *mut CppGCManagedWrapper); }
}

impl FinalizerTraitImpl_ExternalStringResourceWrapper_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ExternalStringResourceWrapper::dtor(obj as *mut ExternalStringResourceWrapper);
    }
}

impl FinalizerTraitImpl_MicrotaskQueue_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { MicrotaskQueue::dtor(obj as *mut MicrotaskQueue); }
}

impl FinalizerTraitImpl_WasmMemoryMapDescriptor_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { WasmMemoryMapDescriptor::dtor(obj as *mut WasmMemoryMapDescriptor); }
}

impl FinalizerTraitImpl_ChannelWrapper_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChannelWrapper_vtable)).destroy)(obj as *mut ChannelWrapper);
    }
}

impl FinalizerTraitImpl_TaskInfo_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const TaskInfo_vtable)).destroy)(obj as *mut TaskInfo);
    }
}

impl FinalizerTraitImpl_CppGCManagedWrapper_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CppGCManagedWrapper_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_ExternalStringResourceWrapper_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        FinalizerTraitImpl_ExternalStringResourceWrapper_1_Destructor::Call(obj);
    }
}

impl FinalizerTraitImpl_MicrotaskQueue_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_MicrotaskQueue_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_WasmMemoryMapDescriptor_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_WasmMemoryMapDescriptor_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_ChannelWrapper_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ChannelWrapper_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_TaskInfo_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_TaskInfo_1_Destructor::Call(obj); }
}

// The FinalizerTrait is used to determine if a type requires finalization and
// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_V8Console {
    pub _empty: u8,
}

impl FinalizerTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CppGCManagedWrapper_1::Finalize(obj); }
}

impl FinalizerTrait_ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ExternalStringResourceWrapper_1::Finalize(obj); }
}

impl FinalizerTrait_MicrotaskQueue {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_MicrotaskQueue_1::Finalize(obj); }
}

impl FinalizerTrait_WasmMemoryMapDescriptor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_WasmMemoryMapDescriptor_1::Finalize(obj); }
}

impl FinalizerTrait_ChannelWrapper {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ChannelWrapper_1::Finalize(obj); }
}

impl FinalizerTrait_TaskInfo {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_TaskInfo_1::Finalize(obj); }
}

impl FinalizerTrait_V8Console {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

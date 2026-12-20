//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::imports::__hash_memory;
use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::src::ast::scopes::Scope;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::node::Node;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::injected_script::EvaluateCallback;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, NodeBase, ValueNode, VirtualObject};
use crate::src::objects::instance_type::InstanceType;
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::wasm::module_compiler::AsyncCompileJob;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher_WeakPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Zone_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_DeoptFrame_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_NodeBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_VirtualObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_WasmCode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_PageMemoryRegion_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TraceStateObserver_ptr {
    pub _empty: u8,
}

impl hash_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AllocationObserver_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MutablePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Sample_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AsyncCompileJob_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NativeModule_ptr {
    pub _empty: u8,
}

impl hash_NativeModule_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmCode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmWrapperHandle_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WeakPtr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_EvaluateCallback_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_V8DebuggerAgentImpl_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_V8RuntimeAgentImpl_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_void_ptr {
    pub _empty: u8,
}

impl hash_const_Zone_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Zone) -> usize {
        let mut u = rt::room!(hash_const_Zone_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Zone_ptr_call_Union>())
    }
}

impl hash_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const BasicBlock) -> usize {
        let mut u = rt::room!(hash_const_BasicBlock_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_BasicBlock_ptr_call_Union>())
    }
}

impl hash_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const DeoptFrame) -> usize {
        let mut u = rt::room!(hash_const_DeoptFrame_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_DeoptFrame_ptr_call_Union>())
    }
}

impl hash_const_NodeBase_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const NodeBase) -> usize {
        let mut u = rt::room!(hash_const_NodeBase_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_NodeBase_ptr_call_Union>())
    }
}

impl hash_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const VirtualObject) -> usize {
        let mut u = rt::room!(hash_const_VirtualObject_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_VirtualObject_ptr_call_Union>())
    }
}

impl hash_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const WasmCode) -> usize {
        let mut u = rt::room!(hash_const_WasmCode_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_WasmCode_ptr_call_Union>())
    }
}

impl hash_const_void_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const rt::c_void) -> usize {
        let mut u = rt::room!(hash_const_void_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_void_ptr_call_Union>())
    }
}

impl hash_PageMemoryRegion_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut PageMemoryRegion) -> usize {
        let mut u = rt::room!(hash_PageMemoryRegion_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_PageMemoryRegion_ptr_call_Union>())
    }
}

impl hash_i32_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut i32) -> usize {
        let mut u = rt::room!(hash_i32_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_i32_ptr_call_Union>())
    }
}

impl hash_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut TracingController_TraceStateObserver) -> usize {
        let mut u = rt::room!(hash_TraceStateObserver_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_TraceStateObserver_ptr_call_Union>())
    }
}

impl hash_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut AllocationObserver) -> usize {
        let mut u = rt::room!(hash_AllocationObserver_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_AllocationObserver_ptr_call_Union>())
    }
}

impl hash_Isolate_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Isolate) -> usize {
        let mut u = rt::room!(hash_Isolate_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Isolate_ptr_call_Union>())
    }
}

impl hash_MutablePage_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut MutablePage) -> usize {
        let mut u = rt::room!(hash_MutablePage_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_MutablePage_ptr_call_Union>())
    }
}

impl hash_Sample_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut SamplingHeapProfiler_Sample) -> usize {
        let mut u = rt::room!(hash_Sample_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Sample_ptr_call_Union>())
    }
}

impl hash_Scope_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Scope) -> usize {
        let mut u = rt::room!(hash_Scope_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Scope_ptr_call_Union>())
    }
}

impl hash_Node_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Node) -> usize {
        let mut u = rt::room!(hash_Node_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Node_ptr_call_Union>())
    }
}

impl hash_ValueNode_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut ValueNode) -> usize {
        let mut u = rt::room!(hash_ValueNode_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_ValueNode_ptr_call_Union>())
    }
}

impl hash_AsyncCompileJob_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut AsyncCompileJob) -> usize {
        let mut u = rt::room!(hash_AsyncCompileJob_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_AsyncCompileJob_ptr_call_Union>())
    }
}

impl hash_NativeModule_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut NativeModule) -> usize {
        let mut u = rt::room!(hash_NativeModule_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_NativeModule_ptr_call_Union>())
    }
}

impl hash_WasmCode_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut WasmCode) -> usize {
        let mut u = rt::room!(hash_WasmCode_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_WasmCode_ptr_call_Union>())
    }
}

impl hash_WasmWrapperHandle_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut WasmWrapperHandle) -> usize {
        let mut u = rt::room!(hash_WasmWrapperHandle_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_WasmWrapperHandle_ptr_call_Union>())
    }
}

impl hash_WeakPtr_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut DomainDispatcher_WeakPtr) -> usize {
        let mut u = rt::room!(hash_WeakPtr_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_WeakPtr_ptr_call_Union>())
    }
}

impl hash_EvaluateCallback_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut EvaluateCallback) -> usize {
        let mut u = rt::room!(hash_EvaluateCallback_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_EvaluateCallback_ptr_call_Union>())
    }
}

impl hash_V8DebuggerAgentImpl_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut V8DebuggerAgentImpl) -> usize {
        let mut u = rt::room!(hash_V8DebuggerAgentImpl_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_V8DebuggerAgentImpl_ptr_call_Union>())
    }
}

impl hash_V8RuntimeAgentImpl_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut V8RuntimeAgentImpl) -> usize {
        let mut u = rt::room!(hash_V8RuntimeAgentImpl_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_V8RuntimeAgentImpl_ptr_call_Union>())
    }
}

impl hash_void_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut rt::c_void) -> usize {
        let mut u = rt::room!(hash_void_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_void_ptr_call_Union>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Zone_ptr_call_Union {
    pub __t: *const Zone,
}

impl hash_const_Zone_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_BasicBlock_ptr_call_Union {
    pub __t: *const BasicBlock,
}

impl hash_const_BasicBlock_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_WasmCode_ptr_call_Union {
    pub __t: *const WasmCode,
}

impl hash_const_WasmCode_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_NodeBase_ptr_call_Union {
    pub __t: *const NodeBase,
}

impl hash_const_NodeBase_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_DeoptFrame_ptr_call_Union {
    pub __t: *const DeoptFrame,
}

impl hash_const_DeoptFrame_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_VirtualObject_ptr_call_Union {
    pub __t: *const VirtualObject,
}

impl hash_const_VirtualObject_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_void_ptr_call_Union {
    pub __t: *const rt::c_void,
}

impl hash_const_void_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_V8DebuggerAgentImpl_ptr_call_Union {
    pub __t: *mut V8DebuggerAgentImpl,
}

impl hash_V8DebuggerAgentImpl_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AllocationObserver_ptr_call_Union {
    pub __t: *mut AllocationObserver,
}

impl hash_AllocationObserver_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_PageMemoryRegion_ptr_call_Union {
    pub __t: *mut PageMemoryRegion,
}

impl hash_PageMemoryRegion_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Sample_ptr_call_Union {
    pub __t: *mut SamplingHeapProfiler_Sample,
}

impl hash_Sample_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MutablePage_ptr_call_Union {
    pub __t: *mut MutablePage,
}

impl hash_MutablePage_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_V8RuntimeAgentImpl_ptr_call_Union {
    pub __t: *mut V8RuntimeAgentImpl,
}

impl hash_V8RuntimeAgentImpl_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Node_ptr_call_Union {
    pub __t: *mut Node,
}

impl hash_Node_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmCode_ptr_call_Union {
    pub __t: *mut WasmCode,
}

impl hash_WasmCode_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_EvaluateCallback_ptr_call_Union {
    pub __t: *mut EvaluateCallback,
}

impl hash_EvaluateCallback_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AsyncCompileJob_ptr_call_Union {
    pub __t: *mut AsyncCompileJob,
}

impl hash_AsyncCompileJob_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ValueNode_ptr_call_Union {
    pub __t: *mut ValueNode,
}

impl hash_ValueNode_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Isolate_ptr_call_Union {
    pub __t: *mut Isolate,
}

impl hash_Isolate_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmWrapperHandle_ptr_call_Union {
    pub __t: *mut WasmWrapperHandle,
}

impl hash_WasmWrapperHandle_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TraceStateObserver_ptr_call_Union {
    pub __t: *mut TracingController_TraceStateObserver,
}

impl hash_TraceStateObserver_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WeakPtr_ptr_call_Union {
    pub __t: *mut DomainDispatcher_WeakPtr,
}

impl hash_WeakPtr_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Scope_ptr_call_Union {
    pub __t: *mut Scope,
}

impl hash_Scope_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NativeModule_ptr_call_Union {
    pub __t: *mut NativeModule,
}

impl hash_NativeModule_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i32_ptr_call_Union {
    pub __t: *mut i32,
}

impl hash_i32_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_void_ptr_call_Union {
    pub __t: *mut rt::c_void,
}

impl hash_void_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_Builtin {
    pub _empty: u8,
}

impl __hash_impl_Builtin {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_InstanceType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_Bytecode {
    pub _empty: u8,
}

impl __hash_impl_Builtin {
    #[inline]
    pub unsafe fn call(self, __v: Builtin) -> usize {
        (*(&mut rt::zeroed!(hash_i32) as *mut hash_i32 as *const __hash_impl_i32)).call(__v)
    }
}

impl __hash_impl_InstanceType {
    #[inline]
    pub unsafe fn call(self, __v: InstanceType) -> usize {
        (*(&mut rt::zeroed!(hash_u16) as *mut hash_u16 as *const __hash_impl_u16)).call(__v)
    }
}

impl __hash_impl_Bytecode {
    #[inline]
    pub unsafe fn call(self, __v: Bytecode) -> usize {
        (*(&mut rt::zeroed!(hash_u8) as *mut hash_u8 as *const __hash_impl_u8)).call(__v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_i32 {
    pub _empty: u8,
}

impl __hash_impl_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign___hash_impl_i32_ref_c6186(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_u32 {
    pub _empty: u8,
}

impl __hash_impl_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_u16 {
    pub _empty: u8,
}

impl __hash_impl_bool {
    #[inline]
    pub unsafe fn call(self, __v: bool) -> usize { __v as usize }
}

impl __hash_impl_i32 {
    #[inline]
    pub unsafe fn call(self, __v: i32) -> usize { __v as usize }
}

impl __hash_impl_u8 {
    #[inline]
    pub unsafe fn call(self, __v: u8) -> usize { __v as usize }
}

impl __hash_impl_u32 {
    #[inline]
    pub unsafe fn call(self, __v: u32) -> usize { __v as usize }
}

impl __hash_impl_u16 {
    #[inline]
    pub unsafe fn call(self, __v: u16) -> usize { __v as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i32 {
    pub _empty: u8,
}

impl hash_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_hash_i32_ref_c5c71(this: *mut Self, mut p1: Self) -> *mut Self {
        __hash_impl_i32::__Cr_op_assign___hash_impl_i32_ref_c6186(
            this as *mut __hash_impl_i32,
            *(&raw mut p1 as *mut __hash_impl_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u32 {
    pub _empty: u8,
}

impl hash_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        __hash_impl_u32::op_assign(this as *mut __hash_impl_u32, *(&raw mut p1 as *mut __hash_impl_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Builtin {
    pub _empty: u8,
}

impl hash_Builtin {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        __hash_impl_Builtin::op_assign(this as *mut __hash_impl_Builtin, *(&raw mut p1 as *mut __hash_impl_Builtin));
        this
    }
}

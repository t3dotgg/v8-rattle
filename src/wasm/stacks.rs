// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/stacks.cc, src/wasm/stacks.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, KB, MB, NULL_ADDRESS};
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::New;
use crate::lib::algorithm::clamp;
use crate::lib::atomic::{
    AtomicBaseFalse, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::type_traits::CallWithIndex;
use crate::lib::utility::pair;
use crate::lib::vector::VectorStackMemory;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::vector::Vector;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::execution::frames::{FirstStackOnly, StackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::heap::{Heap, HeapState};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::utils::allocation::{Malloced, get_platform_page_allocator, set_permissions_void};
use crate::src::utils::utils::printf;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, TypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_constants::INVALID_CANONICAL_INDEX;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_PARAMS;
use crate::src::wasm::wasm_objects::{WasmContinuationObject, WasmFuncRef, WasmStackObject};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpBuffer {
    pub sp: usize,
    pub fp: usize,
    pub pc: usize,
    pub stack_limit: Ptr<rt::c_void>,
    pub parent: Ptr<StackMemory>,
    pub is_on_central_stack: bool,
    pub state: StackState,
}

impl JumpBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sp: 0,
            fp: 0,
            pc: 0,
            stack_limit: Ptr::null(),
            parent: Ptr::null(),
            is_on_central_stack: false,
            state: StackState::Active,
        }
    }
}

/// We track the state below to prevent stack corruptions under the sandbox
/// security model.
/// Assuming that the external pointer to the jump buffer has been corrupted
/// and replaced with a different jump buffer, we check its state before
/// resuming it to verify that it is not Active or Retired.
/// The distinction between Suspended and Inactive may not be strictly
/// necessary since we currently always pass a single JS value in the return
/// register across stacks (either the Promise, the result of the Promise, or
/// the result of the export). However adding a state does not cost anything
/// and is more robust against potential changes in the calling conventions.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackState {
    /// The (unique) active stack. The jump buffer is invalid in that
    /// state.
    Active,
    /// A stack suspended by WasmSuspend.
    Suspended,
    /// A parent/ancestor of the active stack. In other words, a
    /// stack that either called or resumed a suspendable stack.
    Inactive,
    /// A finished stack. The jump buffer is invalid in that state.
    Retired,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory {
    pub base: ManagedResource,
    pub limit: Ptr<u8>,
    pub size: usize,
    pub owned: bool,
    pub jmpbuf: JumpBuffer,
    /// Stable ID.
    pub id: i32,
    /// Index of this stack in the global Isolate::wasm_stacks() vector. This
    /// allows us to add and remove from the vector in constant time (see
    /// return_switch()).
    pub index: usize,
    /// Top of the central stack when this stack becomes inactive.
    pub central_stack_sp: usize,
    pub stack_switch_info: StackSwitchInfo,
    pub first_segment: Ptr<StackMemoryStackSegment>,
    pub active_segment: Ptr<StackMemoryStackSegment>,
    /// WasmFX specific fields below.
    /// Last continuation object created from this stack. The code traps if we
    /// attempt to resume it with any other continuation object.
    pub current_cont: Tagged<WasmContinuationObject>,
    pub func_ref: Tagged<WasmFuncRef>,
    pub stack_obj: Tagged<WasmStackObject>,
    /// Param type vector, to know which bound arguments are references and need to
    /// be visited by the GC. The memory is owned by the type canonicalizer.
    pub param_types: Vector<CanonicalValueType>,
    pub arg_buffer: usize,
    pub num_bound_args: i32,
    /// Signature of {current_cont}. This field is set when the stack is suspended
    /// or switched out of, and compared to the continuation type immediate when
    /// the continuation is consumed, in order to enforce type safety if
    /// continuation objects are corrupted inside the sandbox. Continuations are
    /// not castable so the canonical signature index must match exactly.
    pub signature_id: CanonicalTypeIndex,
    /// Pointer to the WasmCode that executed the resume instruction that switched
    /// out of this stack. Used to quickly find the effect handler table during
    /// suspend.
    /// The GC keeps this code alive via the stack's top Wasm frame, so we don't
    /// need to track it explicitly here.
    /// The pointer is cleared when we return/suspend back to this stack to avoid
    /// keeping a dangling pointer if the frame is popped.
    pub wasm_code: Ptr<WasmCode>,
    /// Generational state for optimizing minor GC root iteration on suspended
    /// stacks.
    pub contains_only_old_pointers: bool,
}

rt::derives!(StackMemory, base: ManagedResource);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemoryStackSegment {
    pub limit: Ptr<u8>,
    pub size: usize,
    /// References to segments of segmented stack
    pub next_segment: Ptr<StackMemoryStackSegment>,
    pub prev_segment: Ptr<StackMemoryStackSegment>,
    pub parent_frame_fp: usize,
}

impl StackMemoryStackSegment {
    #[inline]
    pub unsafe fn base(&self) -> usize { self.limit.add(self.size).raw() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSwitchInfo {
    /// Source FP and target SP of the frame that switched to the central stack.
    /// The source FP is in the secondary stack, the target SP is in the central
    /// stack.
    /// The stack cannot be suspended while it is on the central stack, so there
    /// can be at most one switch for a given stack.
    pub source_fp: usize,
    pub target_sp: usize,
}

impl StackSwitchInfo {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.source_fp != NULL_ADDRESS }
}

impl StackMemory {
    #[inline]
    pub unsafe fn make() -> unique_ptr<Self, default_delete<Self>> {
        let p = Malloced::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn base(&self) -> usize {
        let memory_limit: usize = if !self.active_segment.is_null() {
            self.active_segment.base()
        } else {
            self.limit.add(self.size).raw() as usize
        };
        let stack_base_safety_offset: i32 = 0;
        memory_limit - stack_base_safety_offset as usize
    }

    #[inline]
    pub unsafe fn set_current_continuation(&self, cont: Tagged<WasmContinuationObject>) {
        self.m().current_cont = cont;
        self.m().contains_only_old_pointers = false;
    }

    #[inline]
    pub unsafe fn set_stack_obj(&self, stack: Tagged<WasmStackObject>) { self.m().stack_obj = stack; }

    #[inline]
    pub unsafe fn stack_obj(&self) -> Tagged<WasmStackObject> { self.stack_obj }

    #[inline]
    pub unsafe fn jmpbuf(&self) -> Ptr<JumpBuffer> { self.jmpbuf.p() }

    #[inline]
    pub unsafe fn contains(&self, addr: usize) -> bool {
        if !self.owned {
            return self.limit.raw() as usize <= addr && addr <= self.base();
        }
        let mut segment = self.first_segment;
        while !segment.is_null() {
            if segment.limit.raw() as usize <= addr && addr <= segment.base() {
                return true;
            }
            if segment == self.active_segment {
                break;
            }
            segment = segment.next_segment;
        }
        false
    }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }

    #[inline]
    pub unsafe fn is_active(&self) -> bool { matches!(self.jmpbuf.state, StackState::Active) }

    #[inline]
    pub unsafe fn set_index(&self, index: usize) { self.m().index = index; }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.index }

    #[inline]
    pub unsafe fn allocated_size(&self) -> usize {
        let mut size: usize = 0;
        let mut segment = self.first_segment;
        while !segment.is_null() {
            size = size.wrapping_add(segment.size);
            segment = segment.next_segment;
        }
        size
    }

    /// We record the fp of the segment's parent frame (relocated to just below the
    /// return slots) to facilitate shrinking the current segment on return.
    #[inline]
    pub unsafe fn parent_frame_fp(&self) -> usize { self.active_segment.parent_frame_fp }

    #[inline]
    pub unsafe fn set_contains_only_old_pointers(&self, value: bool) { self.m().contains_only_old_pointers = value; }
}

impl StackSwitchInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { source_fp: NULL_ADDRESS, target_sp: NULL_ADDRESS } }
}

impl StackMemory {
    #[inline]
    pub unsafe fn stack_switch_info(&self) -> Ptr<StackSwitchInfo> { self.stack_switch_info.p() }

    #[inline]
    pub unsafe fn set_stack_switch_info(&self, fp: usize, sp: usize) {
        self.m().stack_switch_info = StackSwitchInfo { source_fp: fp, target_sp: sp };
    }

    #[inline]
    pub unsafe fn clear_stack_switch_info(&self) { self.m().stack_switch_info.source_fp = NULL_ADDRESS; }

    #[inline]
    pub unsafe fn set_func_ref(&self, func_ref: Tagged<WasmFuncRef>) { self.m().func_ref = func_ref; }

    #[inline]
    pub unsafe fn func_ref_offset() -> i32 { offset_of!(Self, func_ref) as i32 }

    #[inline]
    pub unsafe fn js_growable_stack_limit_margin_kb() -> i32 {
        if !V8_FLAGS.wasm_growable_stacks.to_value() {
            return 40;
        }
        // The limiting factor for this margin is the stack space used by outgoing
        // stack parameters in wasm. They can take up to 16KB (1000 simd
        // parameters, minus register parameters) and are not taken into account
        // by stack checks.
        // TODO(42204615): look into changing the stack check to take outgoing
        // stack parameters into account.
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS == 1000) };
        20
    }

    #[inline]
    pub unsafe fn stack_switch_source_fp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info) + offset_of!(StackSwitchInfo, source_fp)) as u32
    }

    #[inline]
    pub unsafe fn stack_switch_target_sp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info) + offset_of!(StackSwitchInfo, target_sp)) as u32
    }

    #[inline]
    pub unsafe fn current_continuation_offset() -> u32 { offset_of!(Self, current_cont) as u32 }

    #[inline]
    pub unsafe fn signature_id_offset() -> u32 { offset_of!(Self, signature_id) as u32 }

    #[inline]
    pub unsafe fn set_signature_id(&self, id: CanonicalTypeIndex) { self.m().signature_id = id; }

    #[inline]
    pub unsafe fn wasm_code_offset() -> u32 { offset_of!(Self, wasm_code) as u32 }

    #[inline]
    pub unsafe fn wasm_code(&self) -> Ptr<WasmCode> { self.wasm_code }

    #[inline]
    pub unsafe fn set_wasm_code(&self, code: Ptr<WasmCode>) { self.m().wasm_code = code; }

    #[inline]
    pub unsafe fn arg_buffer_offset() -> u32 { offset_of!(Self, arg_buffer) as u32 }

    #[inline]
    pub unsafe fn set_arg_buffer(&self, addr: usize) { self.m().arg_buffer = addr; }

    #[inline]
    pub unsafe fn set_param_types(&self, types: Vector<CanonicalValueType>) { self.m().param_types = types; }

    #[inline]
    pub unsafe fn bind_arguments(&self, count: i32) {
        self.m().num_bound_args = self.num_bound_args.wrapping_add(count);
        // DCHECK_LE(num_bound_args, param_types.size());
    }

    #[inline]
    pub unsafe fn clear_bound_args(&self) {
        self.m().param_types = Vector::<CanonicalValueType>::new();
        self.m().arg_buffer = NULL_ADDRESS;
        self.m().num_bound_args = 0;
    }

    #[inline]
    pub unsafe fn central_stack_sp(&self) -> usize { self.central_stack_sp }

    #[inline]
    pub unsafe fn set_central_stack_sp(&self, sp: usize) { self.m().central_stack_sp = sp; }

    #[inline]
    pub unsafe fn has_frames(&self) -> bool {
        !((matches!(self.jmpbuf.state, StackState::Suspended) && self.jmpbuf.fp == NULL_ADDRESS)
            || matches!(self.jmpbuf.state, StackState::Retired))
    }
}

pub const STACK_SP_OFFSET: i32 = (offset_of!(StackMemory, jmpbuf) as u32 as usize + offset_of!(JumpBuffer, sp)) as i32;

pub const STACK_FP_OFFSET: i32 = (offset_of!(StackMemory, jmpbuf) as u32 as usize + offset_of!(JumpBuffer, fp)) as i32;

pub const STACK_PC_OFFSET: i32 = (offset_of!(StackMemory, jmpbuf) as u32 as usize + offset_of!(JumpBuffer, pc)) as i32;

pub const STACK_PARENT_OFFSET: i32 =
    (offset_of!(StackMemory, jmpbuf) as u32 as usize + offset_of!(JumpBuffer, parent)) as i32;

/// A pool of "finished" stacks, i.e. stacks whose last frame have returned and
/// whose memory can be reused for new suspendable computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackPool {
    pub freelist: VectorStackMemory,
    pub size: usize,
}

impl StackPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { freelist: VectorStackMemory::new(), size: 0 } }

    #[inline]
    pub unsafe fn destroy(&self) { self.freelist.destroy_2(); }
}

pub unsafe fn iterate_wasm_fx_arg_buffer_canonical_value_type(
    types: Vector<CanonicalValueType>,
    callback: FunctionRef<unsafe fn(usize, usize, i32)>,
) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = types.index(i as usize).value_kind_full_size();
        offset = round_up_value_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i -= 1;
    }
    offset
}

pub unsafe fn iterate_wasm_fx_arg_buffer_value_type(
    types: Vector<ValueType>,
    callback: FunctionRef<unsafe fn(usize, usize, i32)>,
) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = types.index(i as usize).value_kind_full_size();
        offset = round_up_value_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i -= 1;
    }
    offset
}

rt::forward!(Vector<CanonicalValueType> as IterateWasmFxArgBuffer: iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef<unsafe fn(usize, usize, i32)>) -> i32 = iterate_wasm_fx_arg_buffer_canonical_value_type);
rt::forward!(Vector<ValueType> as IterateWasmFxArgBuffer: iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef<unsafe fn(usize, usize, i32)>) -> i32 = iterate_wasm_fx_arg_buffer_value_type);

pub trait IterateWasmFxArgBuffer: Sized {
    unsafe fn iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef<unsafe fn(usize, usize, i32)>) -> i32;
}

pub unsafe fn get_buffer_size_and_alignment_for<T: Copy>(mut types: Vector<T>) -> pair<i32, i32>
where
    Vector<T>: IterateWasmFxArgBuffer,
    function_ref::FunctionRef<unsafe fn(usize, usize, i32)>:
        New<GetBufferSizeAndAlignmentForClosure<T>, Ptr<GetBufferSizeAndAlignmentForClosure<T>>>,
{
    let mut alignment = SYSTEM_POINTER_SIZE;
    let size = <Vector<T> as IterateWasmFxArgBuffer>::iterate_wasm_fx_arg_buffer(
        types,
        FunctionRef::<unsafe fn(usize, usize, i32)>::new::<GetBufferSizeAndAlignmentForClosure<T>>(Ptr::to(
            &mut GetBufferSizeAndAlignmentForClosure::<T> { alignment: alignment.p(), types: types.p() },
        )),
    );
    pair::with_u1(size, alignment)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetBufferSizeAndAlignmentForClosure<T> {
    pub alignment: Ptr<i32>,
    pub types: Ptr<Vector<T>>,
}

impl GetBufferSizeAndAlignmentForClosure<CanonicalValueType> {
    #[inline]
    pub unsafe fn call(&self, index: usize, offset: i32) {
        *self.alignment.m() = (*self.alignment).max(self.types.index(index).value_kind_full_size());
    }
}

impl GetBufferSizeAndAlignmentForClosure<ValueType> {
    #[inline]
    pub unsafe fn call(&self, index: usize, offset: i32) {
        *self.alignment.m() = (*self.alignment).max(self.types.index(index).value_kind_full_size());
    }
}

rt::forward!(GetBufferSizeAndAlignmentForClosure<CanonicalValueType> as CallWithIndex: call(&self, index: usize, offset: i32) = Self::call);
rt::forward!(GetBufferSizeAndAlignmentForClosure<ValueType> as CallWithIndex: call(&self, index: usize, offset: i32) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitor {
    pub base: RootVisitor,
    pub found_young: bool,
}

rt::derives!(YoungPointerTrackingVisitor, base: RootVisitor);

impl YoungPointerTrackingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), found_young: false };
        this.vptr = Ptr::new(rt::table!(YOUNG_POINTER_TRACKING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        if self.found_young {
            return;
        }
        let slot = start;
        while slot.lt(end.base) {
            let obj = slot.deref();
            // Stack slots only hold strong references or Smis; weak references
            // cannot appear on the execution stack.
            if (obj.ptr() as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize
                && HeapLayout::in_young_generation(obj)
            {
                self.m().found_young = true;
                return;
            }
            slot.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn found_young(&self) -> bool { self.found_young }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitorVtable {
    pub destroy: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub delete: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub visit_root_pointers: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut YoungPointerTrackingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut YoungPointerTrackingVisitor, u32),
    pub collector: unsafe fn(*const YoungPointerTrackingVisitor) -> i32,
}

pub static YOUNG_POINTER_TRACKING_VISITOR_VTABLE: rt::Const<(rt::VTable<YoungPointerTrackingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: YoungPointerTrackingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl StackMemory {
    /// Returns a non-owning view of the central stack. This may be
    /// the simulator's stack when running on the simulator.
    pub unsafe fn get_central_stack_view(isolate: Ptr<Isolate>) -> Ptr<Self> {
        let view = SimulatorStack::get_central_stack_view(isolate);
        let p = Malloced::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct_with_limit(view.begin(), view.size());
        p
    }

    pub unsafe fn update_central_stack_limit(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!self.owned);
        let view = SimulatorStack::get_central_stack_view(isolate);
        self.m().limit = view.begin();
        self.m().size = view.size();
    }

    pub unsafe fn destroy(&self) {
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(c"Delete stack #%d\n".p(), rt::va!(self.id));
        }
        let mut segment = self.first_segment;
        while !segment.is_null() {
            let next_segment = segment.next_segment;
            if !segment.is_null() {
                segment.destroy();
                rt::operator_delete(segment.cast::<rt::c_void>());
            }
            segment = next_segment;
        }
    }

    pub unsafe fn limit(&self) -> usize {
        (if !self.active_segment.is_null() { self.active_segment.limit } else { self.limit }).raw() as usize
    }

    pub unsafe fn jslimit(&self) -> Ptr<rt::c_void> {
        (if !self.active_segment.is_null() { self.active_segment.limit } else { self.limit })
            .offset(
                if self.owned { Self::js_growable_stack_limit_margin_kb().wrapping_mul(KB) } else { 40 * KB } as isize
            )
            .cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This constructor allocates a new stack segment.
    pub unsafe fn construct(&self) {
        *self.p().cast::<ManagedResource>().m() = ManagedResource::new();
        self.m().owned = true;
        self.m().jmpbuf = JumpBuffer::new();
        self.m().central_stack_sp = NULL_ADDRESS;
        self.m().stack_switch_info = StackSwitchInfo::new();
        self.m().first_segment = Ptr::null();
        self.m().active_segment = Ptr::null();
        self.m().current_cont = <Tagged<WasmContinuationObject>>::new();
        self.m().func_ref = <Tagged<WasmFuncRef>>::new();
        self.m().stack_obj = <Tagged<WasmStackObject>>::new();
        self.m().param_types = Vector::<CanonicalValueType>::new();
        self.m().arg_buffer = NULL_ADDRESS;
        self.m().num_bound_args = 0;
        self.m().signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        self.m().wasm_code = Ptr::null();
        self.m().contains_only_old_pointers = false;
        self.m().id = NEXT_ID.p().fetch_add(1, MEMORY_ORDER_SEQ_CST);
        let js_stack_size_kb = V8_FLAGS.wasm_stack_switching_stack_size.to_value() as usize;
        // v8_flags.stack_size is a size of the central stack and maximum
        // size of a secondary stack to grow.
        let size_limit = V8_FLAGS.stack_size.to_value() as usize;
        let allocator = get_platform_page_allocator();
        let page_size = allocator.allocate_page_size();
        let initial_size = size_limit
            .min(js_stack_size_kb.wrapping_add(Self::js_growable_stack_limit_margin_kb() as usize))
            .wrapping_mul(KB as usize);
        let p = rt::operator_new(size_of::<StackMemoryStackSegment>()).cast::<StackMemoryStackSegment>();
        p.construct(rt::div(round_up_usize(initial_size, page_size as isize), page_size));
        self.m().first_segment = p;
        self.m().active_segment = self.first_segment;
        self.m().size = self.first_segment.size;
        self.m().limit = self.first_segment.limit;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Allocate stack #%d (limit: %p, base: %p, size: %zu)\n".p(),
                rt::va!(self.id, self.limit, self.limit.add(self.size), self.size),
            );
        }
    }
}

pub static NEXT_ID: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::new(atomic::<i32, __atomic_base<i32>> {
    base: __atomic_base::<i32> {
        base: AtomicBaseFalse::<i32, __cxx_atomic_base_impl<i32>> {
            __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                base: __cxx_atomic_base_impl::<i32> { __a_value: 1 },
                _of: PhantomData,
            },
            _of: PhantomData,
        },
    },
    _of: PhantomData,
});

impl StackMemory {
    /// Overload to represent a view of the libc stack.
    pub unsafe fn construct_with_limit(&self, limit: Ptr<u8>, size: usize) {
        *self.p().cast::<ManagedResource>().m() = ManagedResource::new();
        self.m().limit = limit;
        self.m().size = size;
        self.m().owned = false;
        self.m().jmpbuf = JumpBuffer::new();
        self.m().central_stack_sp = NULL_ADDRESS;
        self.m().stack_switch_info = StackSwitchInfo::new();
        self.m().first_segment = Ptr::null();
        self.m().active_segment = Ptr::null();
        self.m().current_cont = <Tagged<WasmContinuationObject>>::new();
        self.m().func_ref = <Tagged<WasmFuncRef>>::new();
        self.m().stack_obj = <Tagged<WasmStackObject>>::new();
        self.m().param_types = Vector::<CanonicalValueType>::new();
        self.m().arg_buffer = NULL_ADDRESS;
        self.m().num_bound_args = 0;
        self.m().signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        self.m().wasm_code = Ptr::null();
        self.m().contains_only_old_pointers = false;
        self.m().id = 0;
    }
}

#[cfg(not(feature = "libv8.so"))]
impl StackMemoryStackSegment {
    pub unsafe fn construct(&self, pages: usize) {
        self.m().next_segment = Ptr::null();
        self.m().prev_segment = Ptr::null();
        self.m().parent_frame_fp = 0;
        rt::dcheck!(pages >= 1);
        let allocator = get_platform_page_allocator();
        let page_size = allocator.allocate_page_size();
        self.m().size = pages.wrapping_mul(page_size);
        // Reserve one guard page before and after the stack memory.
        self.m().limit = allocator
            .allocate_pages(
                Ptr::null(),
                self.size.wrapping_add(2usize.wrapping_mul(page_size)),
                allocator.allocate_page_size(),
                PageAllocatorPermission::NoAccess,
            )
            .cast();
        if self.limit.is_null()
            || !set_permissions_void(
                allocator,
                self.limit.add(page_size).cast(),
                self.size,
                PageAllocatorPermission::ReadWrite,
            )
        {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"StackMemory::StackSegment::StackSegment".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        self.m().limit = self.limit.add(page_size);
    }

    pub unsafe fn destroy(&self) {
        let allocator = get_platform_page_allocator();
        let page_size = allocator.allocate_page_size();
        if !allocator.decommit_pages(
            self.limit.offset((page_size as isize).wrapping_neg()).cast(),
            self.size.wrapping_add(2usize.wrapping_mul(page_size)),
        ) {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Decommit stack memory".p(), NO_OOM_DETAILS.p());
        }
    }
}

impl StackMemory {
    pub unsafe fn iterate_wasm_fx_roots(&self, v: Ptr<RootVisitor>) {
        if !V8_FLAGS.wasm_wasmfx.to_value() {
            return;
        }
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_ptr(self.current_cont.p().raw() as usize),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_ptr(self.func_ref.p().raw() as usize),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_ptr(self.stack_obj.p().raw() as usize),
        );
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            self.param_types,
            rt::function_ref!(move |index: usize, offset: i32| {
                if (index as i32) < self.num_bound_args && self.param_types.index(index).is_ref() {
                    v.dyn_visit_root_pointer(
                        Root::StackRoots,
                        c"wasm cont ref bound argument".p(),
                        FullObjectSlot::with_ptr(self.arg_buffer.wrapping_add(offset as usize)),
                    );
                }
            }),
        );
    }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>, isolate: Ptr<Isolate>, thread: Ptr<ThreadLocalTop>) {
        if self.is_active() {
            rt::local!(
                it = StackFrameIterator::construct_with_thread_local_top_and_first_stack_only(
                    isolate,
                    thread,
                    FirstStackOnly { _empty: 0 }
                )
            );
            while !it.done() {
                it.frame().iterate(v);
                it.advance();
            }
            self.iterate_wasm_fx_roots(v);
        } else if Heap::is_young_generation_collector(v.dyn_collector()) {
            if self.contains_only_old_pointers {
                return;
            }
            let mut tracking_visitor = YoungPointerTrackingVisitor::new();
            rt::local!(it = StackFrameIterator::construct_with_stack(isolate, self.p()));
            while !it.done() {
                it.frame().iterate(v);
                it.frame().iterate(tracking_visitor.p().cast());
                it.advance();
            }
            self.iterate_wasm_fx_roots(v);
            self.iterate_wasm_fx_roots(tracking_visitor.p().cast());
            self.m().contains_only_old_pointers = !tracking_visitor.found_young();
        } else {
            rt::local!(it = StackFrameIterator::construct_with_stack(isolate, self.p()));
            while !it.done() {
                it.frame().iterate(v);
                it.advance();
            }
            self.iterate_wasm_fx_roots(v);
            // Non-GC passes (e.g. Heap::verify under --verify-heap) also use
            // non-young-generation visitors. Only set contains_only_old_pointers to
            // true during an actual Major GC (Mark-Compact), after which the young
            // generation is guaranteed to be empty.
            if matches!(isolate.heap_mut().gc_state(), HeapState::MARK_COMPACT) {
                self.m().contains_only_old_pointers = true;
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn grow(&self, parent_frame_fp: usize, mut min_size: usize) -> bool {
        rt::dcheck!(self.owned);
        while !self.active_segment.next_segment.is_null() && self.active_segment.next_segment.size < min_size {
            // If the next segment is too small to fit the evicted frame, remove it.
            let to_delete = self.active_segment.next_segment;
            self.active_segment.m().next_segment = self.active_segment.next_segment.next_segment;
            if !self.active_segment.next_segment.is_null() {
                self.active_segment.next_segment.m().prev_segment = self.active_segment;
            }
            if !to_delete.is_null() {
                to_delete.destroy();
                rt::operator_delete(to_delete.cast::<rt::c_void>());
            }
        }
        if !self.active_segment.next_segment.is_null() {
            self.m().active_segment = self.active_segment.next_segment;
        } else {
            let allocator = get_platform_page_allocator();
            let page_size = allocator.allocate_page_size();
            let size_limit =
                round_up_value_i32(V8_FLAGS.stack_size.to_value().wrapping_mul(KB), page_size as isize) as usize;
            rt::dcheck!(size_limit >= self.size);
            let room_to_grow = round_down_usize(size_limit.wrapping_sub(self.size), page_size as isize);
            min_size = round_up_usize(min_size, page_size as isize);
            if room_to_grow < min_size {
                if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
                    printf(c"Stack #%d reached the grow limit %zu bytes\n".p(), rt::va!(self.id, size_limit));
                }
                return false;
            }
            let new_size =
                *clamp(Ptr::to(&mut 2usize.wrapping_mul(self.active_segment.size)), min_size.p(), room_to_grow.p());
            rt::dcheck!(rt::rem(new_size, page_size) == 0);
            let new_segment = rt::operator_new(size_of::<StackMemoryStackSegment>()).cast::<StackMemoryStackSegment>();
            new_segment.construct(rt::div(new_size, page_size));
            new_segment.m().prev_segment = self.active_segment;
            self.active_segment.m().next_segment = new_segment;
            self.m().active_segment = new_segment;
        }
        self.active_segment.m().parent_frame_fp = parent_frame_fp;
        self.m().size = self.size.wrapping_add(self.active_segment.size);
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Grow stack #%d by %zu bytes (limit: %p, base: %p)\n".p(),
                rt::va!(
                    self.id,
                    self.active_segment.size,
                    self.active_segment.limit,
                    self.active_segment.limit.add(self.active_segment.size)
                ),
            );
        }
        true
    }

    pub unsafe fn shrink(&self) -> usize {
        rt::dcheck!(self.owned);
        rt::dcheck!(!self.active_segment.prev_segment.is_null());
        let parent_frame_fp = self.active_segment.parent_frame_fp;
        self.m().size = self.size.wrapping_sub(self.active_segment.size);
        self.active_segment.m().parent_frame_fp = 0;
        self.m().active_segment = self.active_segment.prev_segment;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Shrink stack #%d (limit: %p, base: %p)\n".p(),
                rt::va!(self.id, self.active_segment.limit, self.active_segment.limit.add(self.active_segment.size)),
            );
        }
        parent_frame_fp
    }

    pub unsafe fn shrink_to(&self, stack_address: usize) {
        rt::dcheck!(!self.active_segment.is_null());
        while !self.active_segment.is_null() {
            if stack_address <= self.active_segment.base() && stack_address >= self.active_segment.limit.raw() as usize
            {
                return;
            }
            self.shrink();
        }
        unreachable!()
    }

    pub unsafe fn reset(&self) {
        self.m().active_segment = self.first_segment;
        self.m().size = self.active_segment.size;
        self.clear_stack_switch_info();
        self.m().current_cont = <Tagged<WasmContinuationObject>>::new();
        self.m().stack_obj = <Tagged<WasmStackObject>>::new();
        self.m().func_ref = <Tagged<WasmFuncRef>>::new();
        self.m().arg_buffer = NULL_ADDRESS;
        self.m().num_bound_args = 0;
        self.m().param_types = Vector::<CanonicalValueType>::new();
        self.m().signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        self.m().wasm_code = Ptr::null();
        self.m().contains_only_old_pointers = false;
    }

    pub unsafe fn is_valid_continuation(&self, cont: Tagged<WasmContinuationObject>) -> bool {
        self.current_cont.base.base.eq(cont.base.base)
    }
}

impl StackPool {
    /// Gets a stack from the free list if one exists, else allocates it.
    pub unsafe fn get_or_allocate(&self) -> unique_ptr<StackMemory, default_delete<StackMemory>> {
        while V8_FLAGS.wasm_stack_pool_capacity_mb.to_value() >= 0
            && self.size > (V8_FLAGS.wasm_stack_pool_capacity_mb.to_value() as usize).wrapping_mul(MB as usize)
        {
            self.m().size = self.size.wrapping_sub(self.freelist.back_mut().allocated_size());
            self.freelist.pop_back_2();
        }
        let mut stack = unique_ptr::<StackMemory, default_delete<StackMemory>>::new();
        let _stack = rt::guard(stack.p());
        if self.freelist.empty() {
            stack.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(StackMemory::make()).0));
        } else {
            stack.assign_move::<(), (), ()>(self.freelist.back_mut());
            self.freelist.pop_back_2();
            self.m().size = self.size.wrapping_sub(stack.allocated_size());
        }
        core::mem::forget(_stack);
        stack
    }

    /// Adds a finished stack to the free list.
    pub unsafe fn add(&self, mut stack: unique_ptr<StackMemory, default_delete<StackMemory>>) {
        let _stack = rt::guard(stack.p());
        // Add the stack to the pool regardless of MAX_SIZE, because the stack might
        // still be in use by the unwinder.
        // Shrink the freelist lazily when we get the next stack instead.
        self.m().size = self.size.wrapping_add(stack.allocated_size());
        stack.arrow().reset();
        self.freelist.push_back(stack.p());
    }

    /// Decommit the stack memories and empty the freelist.
    pub unsafe fn release_finished_stacks(&self) {
        self.m().size = 0;
        self.freelist.clear_2();
    }

    pub unsafe fn size(&self) -> usize {
        self.freelist
            .size()
            .wrapping_mul(size_of::<unique_ptr<StackMemory, default_delete<StackMemory>>>())
            .wrapping_add(self.size)
    }
}

impl StackMemory {
    pub unsafe fn get_parent_segment_old_fp(&self, child_fp: usize) -> usize {
        let mut segment = self.active_segment;
        while !segment.is_null() {
            if segment.limit.raw() as usize <= child_fp && child_fp <= segment.base() {
                return segment.parent_frame_fp;
            }
            segment = segment.prev_segment;
        }
        0
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/stacks.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

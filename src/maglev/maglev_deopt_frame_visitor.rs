// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-deopt-frame-visitor.h

use std::ptr;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_interpreter_frame_state::CompactInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, ConstructInvokeStubDeoptFrame, DeoptFrame, DeoptInfo, EagerDeoptInfo,
    ForEachSlotIterationMode, FrameType, InlinedAllocation, InlinedArgumentsDeoptFrame, InterpretedDeoptFrame,
    LazyDeoptInfo, NodeBase, ValueNode, VirtualObject, VirtualObjectList,
};
use crate::src::maglev::maglev_loop_peeler::ForEachInput;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor<DeoptInfoT> {
    pub deopt_info: *const DeoptInfoT,
    pub virtual_objects: VirtualObjectList,
}

impl DeoptInfoVisitor<EagerDeoptInfo> {
    #[inline]
    pub unsafe fn for_eager_const(deopt_info: *const EagerDeoptInfo, f: impl Fn(*mut ValueNode) + Copy) {
        let mut visitor = Self::new_2(deopt_info);
        Self::visit_2(&raw mut visitor, DeoptInfo::top_frame(deopt_info as *const DeoptInfo), f);
    }

    #[inline]
    pub unsafe fn for_eager_2(deopt_info: *mut EagerDeoptInfo, f: impl Fn(*mut ValueNode) + Copy) {
        let mut visitor = Self::new(deopt_info);
        Self::visit_ref(&raw mut visitor, DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo), f);
    }

    #[inline]
    pub unsafe fn for_eager<T: Copy>(deopt_info: *mut EagerDeoptInfo, f: impl Fn(*mut T) + Copy)
    where
        Self: VisitSingleFrame<T>,
    {
        let mut visitor = Self::new(deopt_info);
        Self::visit::<T>(&raw mut visitor, DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo), f);
    }
}

impl DeoptInfoVisitor<LazyDeoptInfo> {
    #[inline]
    pub unsafe fn for_lazy_const(deopt_info: *const LazyDeoptInfo, f: impl Fn(*mut ValueNode) + Copy) {
        let mut visitor = Self::new_2(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *const DeoptInfo)).is_null() {
            Self::visit_2(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *const DeoptInfo)),
                f,
            );
        }
        Self::visit_single_frame(&raw mut visitor, DeoptInfo::top_frame(deopt_info as *const DeoptInfo), f);
    }

    #[inline]
    pub unsafe fn for_lazy_2(deopt_info: *mut LazyDeoptInfo, f: impl Fn(*mut ValueNode) + Copy) {
        let mut visitor = Self::new(deopt_info);
        if !DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)).is_null() {
            Self::visit_ref(
                &raw mut visitor,
                DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::visit_single_frame_deopt_frame(
            &raw mut visitor,
            DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn for_lazy<T: Copy>(deopt_info: *mut LazyDeoptInfo, f: impl Fn(*mut T) + Copy)
    where
        Self: VisitSingleFrame<T>,
    {
        let mut visitor = Self::new(deopt_info);
        if !DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)).is_null() {
            Self::visit::<T>(
                &raw mut visitor,
                DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        <Self as VisitSingleFrame<T>>::visit_single_frame(
            &raw mut visitor,
            DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo),
            f,
        );
    }
}

impl<DeoptInfoT: Copy> DeoptInfoVisitor<DeoptInfoT> {
    #[inline]
    pub unsafe fn new_2(deopt_info: *const DeoptInfoT) -> Self {
        Self {
            deopt_info,
            virtual_objects: DeoptFrame::get_virtual_objects(DeoptInfo::top_frame(deopt_info as *const DeoptInfo)),
        }
    }

    #[inline]
    pub unsafe fn new(deopt_info: *mut DeoptInfoT) -> Self {
        Self {
            deopt_info: deopt_info,
            virtual_objects: DeoptFrame::get_virtual_objects(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
        }
    }

    #[inline]
    pub unsafe fn visit_2(this: *mut Self, frame: *const DeoptFrame, f: impl Fn(*mut ValueNode) + Copy) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::visit_2(this, DeoptFrame::parent(frame), f);
        }
        Self::visit_single_frame(this, frame, f);
    }

    #[inline]
    pub unsafe fn visit_ref(this: *mut Self, frame: *mut DeoptFrame, f: impl Fn(*mut ValueNode) + Copy) {
        if !DeoptFrame::parent_mut(frame).is_null() {
            Self::visit_ref(this, DeoptFrame::parent_mut(frame), f);
        }
        Self::visit_single_frame_deopt_frame(this, frame, f);
    }

    #[inline]
    pub unsafe fn visit<T: Copy>(this: *mut Self, frame: *mut DeoptFrame, f: impl Fn(*mut T) + Copy)
    where
        Self: VisitSingleFrame<T>,
    {
        if !DeoptFrame::parent_mut(frame).is_null() {
            Self::visit::<T>(this, DeoptFrame::parent_mut(frame), f);
        }
        <Self as VisitSingleFrame<T>>::visit_single_frame(this, frame, f);
    }

    #[inline]
    pub unsafe fn visit_single_frame(this: *mut Self, frame: *const DeoptFrame, f: impl Fn(*mut ValueNode) + Copy) {
        let updated_f = move |mut node: *mut ValueNode| {
            // DCHECK(!node->template Is<VirtualObject>());
            node = ValueNode::unwrap(node);
            let alloc_ = NodeBase::try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (*node).base.base,
            );
            if !alloc_.is_null() {
                let vobject = VirtualObjectList::find_allocated_with(&raw const (*this).virtual_objects, alloc_);
                if !vobject.is_null()
                    && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
                {
                    VirtualObject::for_each_nested_runtime_input_mut(
                        vobject,
                        (*this).virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        ptr::null(),
                    );
                    return;
                }
            }
            f(node);
        };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                updated_f(InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)));
                CompactInterpreterFrameState::for_each_value_3(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    move |node: *mut ValueNode, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)));
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(*node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)));
                updated_f(ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)));
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(*node);
                }
                updated_f(BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)));
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: impl Fn(*mut ValueNode) + Copy,
    ) {
        let updated_f = move |node: *mut *mut ValueNode| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*this).virtual_objects);
            let alloc_ = NodeBase::try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (**node).base.base,
            );
            if !alloc_.is_null() {
                let vobject = VirtualObjectList::find_allocated_with(&raw const (*this).virtual_objects, alloc_);
                if !vobject.is_null()
                    && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
                {
                    VirtualObject::for_each_nested_runtime_input_mut_2(
                        vobject,
                        (*this).virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        ptr::null(),
                    );
                }
            }
        };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                updated_f(InterpretedDeoptFrame::closure_mut(DeoptFrame::as_interpreted_mut(frame)));
                CompactInterpreterFrameState::for_each_value_2(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_mut(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_mut(frame)),
                    move |node: *mut *mut ValueNode, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(InlinedArgumentsDeoptFrame::closure_mut(DeoptFrame::as_inlined_arguments_mut(frame)));
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(ConstructInvokeStubDeoptFrame::receiver_mut(DeoptFrame::as_construct_stub_mut(frame)));
                updated_f(ConstructInvokeStubDeoptFrame::context_mut(DeoptFrame::as_construct_stub_mut(frame)));
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(BuiltinContinuationDeoptFrame::context_mut(DeoptFrame::as_builtin_continuation_mut(frame)));
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame_3(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: impl Fn(*mut *mut ValueNode) + Copy,
    ) {
        let updated_f = move |node: *mut *mut ValueNode| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*this).virtual_objects);
            let alloc_ = NodeBase::try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (**node).base.base,
            );
            if !alloc_.is_null() {
                let vobject = VirtualObjectList::find_allocated_with(&raw const (*this).virtual_objects, alloc_);
                if !vobject.is_null()
                    && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
                {
                    VirtualObject::for_each_nested_runtime_input_mut_3(
                        vobject,
                        (*this).virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        ptr::null(),
                    );
                    return;
                }
            }
            f(node);
        };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                updated_f(InterpretedDeoptFrame::closure_mut(DeoptFrame::as_interpreted_mut(frame)));
                CompactInterpreterFrameState::for_each_value_2(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_mut(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_mut(frame)),
                    move |node: *mut *mut ValueNode, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(InlinedArgumentsDeoptFrame::closure_mut(DeoptFrame::as_inlined_arguments_mut(frame)));
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(ConstructInvokeStubDeoptFrame::receiver_mut(DeoptFrame::as_construct_stub_mut(frame)));
                updated_f(ConstructInvokeStubDeoptFrame::context_mut(DeoptFrame::as_construct_stub_mut(frame)));
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(BuiltinContinuationDeoptFrame::context_mut(DeoptFrame::as_builtin_continuation_mut(frame)));
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame_2(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: impl Fn(*mut ValueNode) + Copy,
    ) {
        let updated_f = move |node: *mut *mut ValueNode| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*this).virtual_objects);
            let alloc_ = NodeBase::try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (**node).base.base,
            );
            if !alloc_.is_null() {
                let vobject = VirtualObjectList::find_allocated_with(&raw const (*this).virtual_objects, alloc_);
                if !vobject.is_null()
                    && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
                {
                    VirtualObject::for_each_nested_runtime_input_mut(
                        vobject,
                        (*this).virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        ptr::null(),
                    );
                    return;
                }
            }
            f(*node);
        };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                updated_f(InterpretedDeoptFrame::closure_mut(DeoptFrame::as_interpreted_mut(frame)));
                CompactInterpreterFrameState::for_each_value_2(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_mut(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_mut(frame)),
                    move |node: *mut *mut ValueNode, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(InlinedArgumentsDeoptFrame::closure_mut(DeoptFrame::as_inlined_arguments_mut(frame)));
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(ConstructInvokeStubDeoptFrame::receiver_mut(DeoptFrame::as_construct_stub_mut(frame)));
                updated_f(ConstructInvokeStubDeoptFrame::context_mut(DeoptFrame::as_construct_stub_mut(frame)));
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(BuiltinContinuationDeoptFrame::context_mut(DeoptFrame::as_builtin_continuation_mut(frame)));
            }
        }
    }
}

pub trait VisitSingleFrame<T>: Sized {
    unsafe fn visit_single_frame(this: *mut Self, frame: *mut DeoptFrame, f: impl Fn(*mut T) + Copy);
}

impl<DeoptInfoT: Copy> VisitSingleFrame<*mut ValueNode> for DeoptInfoVisitor<DeoptInfoT> {
    #[inline(always)]
    unsafe fn visit_single_frame(this: *mut Self, frame: *mut DeoptFrame, f: impl Fn(*mut *mut ValueNode) + Copy) {
        DeoptInfoVisitor::<DeoptInfoT>::visit_single_frame_deopt_frame_3(this, frame, f)
    }
}

impl<DeoptInfoT: Copy> VisitSingleFrame<ValueNode> for DeoptInfoVisitor<DeoptInfoT> {
    #[inline(always)]
    unsafe fn visit_single_frame(this: *mut Self, frame: *mut DeoptFrame, f: impl Fn(*mut ValueNode) + Copy) {
        DeoptInfoVisitor::<DeoptInfoT>::visit_single_frame_deopt_frame_2(this, frame, f)
    }
}

impl EagerDeoptInfo {
    pub unsafe fn for_each_input_closure(this: *mut Self, f: impl Fn(*mut ValueNode) + Copy) {
        DeoptInfoVisitor::<Self>::for_eager_2(this, f);
    }

    pub unsafe fn for_each_input<T: Copy>(this: *mut Self, f: impl Fn(*mut T) + Copy)
    where
        DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
    {
        DeoptInfoVisitor::<Self>::for_eager::<T>(this, f);
    }
}

impl<T: Copy> ForEachInput<T> for EagerDeoptInfo
where
    DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
{
    #[inline(always)]
    unsafe fn for_each_input(this: *mut Self, f: impl Fn(*mut T) + Copy) {
        EagerDeoptInfo::for_each_input::<T>(this, f)
    }
}

impl EagerDeoptInfo {
    pub unsafe fn for_each_input_closure_2(this: *const Self, f: impl Fn(*mut ValueNode) + Copy) {
        DeoptInfoVisitor::<Self>::for_eager_const(this, f);
    }
}

impl LazyDeoptInfo {
    pub unsafe fn for_each_input_closure(this: *mut Self, f: impl Fn(*mut ValueNode) + Copy) {
        DeoptInfoVisitor::<Self>::for_lazy_2(this, f);
    }

    pub unsafe fn for_each_input<T: Copy>(this: *mut Self, f: impl Fn(*mut T) + Copy)
    where
        DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
    {
        DeoptInfoVisitor::<Self>::for_lazy::<T>(this, f);
    }
}

impl<T: Copy> ForEachInput<T> for LazyDeoptInfo
where
    DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
{
    #[inline(always)]
    unsafe fn for_each_input(this: *mut Self, f: impl Fn(*mut T) + Copy) { LazyDeoptInfo::for_each_input::<T>(this, f) }
}

impl LazyDeoptInfo {
    pub unsafe fn for_each_input_closure_2(this: *const Self, f: impl Fn(*mut ValueNode) + Copy) {
        DeoptInfoVisitor::<Self>::for_lazy_const(this, f);
    }
}

impl EagerDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::for_each_input_closure(this, |_: *mut ValueNode| {});
    }
}

impl LazyDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::for_each_input_closure(this, |_: *mut ValueNode| {});
    }
}

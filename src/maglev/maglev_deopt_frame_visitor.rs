// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-deopt-frame-visitor.h

use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_ir::{
    DeoptFrame, DeoptInfo, EagerDeoptInfo, ForEachSlotIterationMode, FrameType, InlinedAllocation, LazyDeoptInfo,
    NodeBase, ValueNode, VirtualObject, VirtualObjectAncestors, VirtualObjectList,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor<DeoptInfoT> {
    pub deopt_info: Ptr<DeoptInfoT>,
    pub virtual_objects: VirtualObjectList,
}

impl DeoptInfoVisitor<EagerDeoptInfo> {
    #[inline]
    pub unsafe fn for_eager_const(deopt_info: Ptr<EagerDeoptInfo>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let visitor = Self::new_2(deopt_info);
        visitor.visit_2(deopt_info.top_frame(), f);
        visitor.visit_own_objects(f);
    }

    #[inline]
    pub unsafe fn for_eager_2(deopt_info: Ptr<EagerDeoptInfo>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let visitor = Self::new(deopt_info);
        visitor.visit_ref(deopt_info.top_frame_mut(), f);
        visitor.visit_own_objects_2(f);
    }

    #[inline]
    pub unsafe fn for_eager<T: Copy>(deopt_info: Ptr<EagerDeoptInfo>, f: impl Fn(Ptr<T>) + Copy)
    where
        Self: VisitSingleFrame<T>,
        VirtualObject: ForEachNestedRuntimeInput<T>,
    {
        let visitor = Self::new(deopt_info);
        visitor.visit::<T>(deopt_info.top_frame_mut(), f);
        visitor.visit_own_objects(f);
    }
}

impl DeoptInfoVisitor<LazyDeoptInfo> {
    #[inline]
    pub unsafe fn for_lazy_const(deopt_info: Ptr<LazyDeoptInfo>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let visitor = Self::new_2(deopt_info);
        if !deopt_info.top_frame().parent().is_null() {
            visitor.visit_2(deopt_info.top_frame().parent(), f);
        }
        visitor.visit_single_frame(deopt_info.top_frame(), f);
        visitor.visit_own_objects(f);
    }

    #[inline]
    pub unsafe fn for_lazy_2(deopt_info: Ptr<LazyDeoptInfo>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let visitor = Self::new(deopt_info);
        if !deopt_info.top_frame_mut().parent_mut().is_null() {
            visitor.visit_ref(deopt_info.top_frame_mut().parent_mut(), f);
        }
        visitor.visit_single_frame_deopt_frame(deopt_info.top_frame_mut(), f);
        visitor.visit_own_objects_2(f);
    }

    #[inline]
    pub unsafe fn for_lazy<T: Copy>(deopt_info: Ptr<LazyDeoptInfo>, f: impl Fn(Ptr<T>) + Copy)
    where
        Self: VisitSingleFrame<T>,
        VirtualObject: ForEachNestedRuntimeInput<T>,
    {
        let visitor = Self::new(deopt_info);
        if !deopt_info.top_frame_mut().parent_mut().is_null() {
            visitor.visit::<T>(deopt_info.top_frame_mut().parent_mut(), f);
        }
        <Self as VisitSingleFrame<T>>::visit_single_frame(&visitor, deopt_info.top_frame_mut(), f);
        visitor.visit_own_objects(f);
    }
}

impl<DeoptInfoT: Copy> DeoptInfoVisitor<DeoptInfoT> {
    #[inline]
    pub unsafe fn new_2(deopt_info: Ptr<DeoptInfoT>) -> Self {
        Self { deopt_info, virtual_objects: deopt_info.cast::<DeoptInfo>().top_frame().get_virtual_objects() }
    }

    #[inline]
    pub unsafe fn new(deopt_info: Ptr<DeoptInfoT>) -> Self {
        Self { deopt_info, virtual_objects: deopt_info.cast::<DeoptInfo>().top_frame_mut().get_virtual_objects() }
    }

    #[inline]
    pub unsafe fn visit_2(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        if !frame.parent().is_null() {
            self.visit_2(frame.parent(), f);
        }
        self.visit_single_frame(frame, f);
    }

    #[inline]
    pub unsafe fn visit_ref(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        if !frame.parent_mut().is_null() {
            self.visit_ref(frame.parent_mut(), f);
        }
        self.visit_single_frame_deopt_frame(frame, f);
    }

    #[inline]
    pub unsafe fn visit<T: Copy>(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<T>) + Copy)
    where
        Self: VisitSingleFrame<T>,
    {
        if !frame.parent_mut().is_null() {
            self.visit::<T>(frame.parent_mut(), f);
        }
        <Self as VisitSingleFrame<T>>::visit_single_frame(self, frame, f);
    }

    /// Visits the objects that belong to these frames alone, each of them once.
    #[inline]
    pub unsafe fn visit_own_objects<T: Copy>(&self, f: impl Fn(Ptr<T>) + Copy)
    where
        VirtualObject: ForEachNestedRuntimeInput<T>,
    {
        let begin = self.virtual_objects.begin();
        let end = self.virtual_objects.end();
        while begin.ne(end) {
            let object = *begin.deref();
            if !object.belongs_to_one_frame() {
                return;
            }
            <VirtualObject as ForEachNestedRuntimeInput<T>>::for_each_nested_runtime_input(
                &object,
                self.virtual_objects,
                f,
                ForEachSlotIterationMode::ForDeopt,
                Ptr::null(),
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn visit_own_objects_2(&self, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let begin = self.virtual_objects.begin();
        let end = self.virtual_objects.end();
        while begin.ne(end) {
            let object = *begin.deref();
            if !object.belongs_to_one_frame() {
                return;
            }
            object.for_each_nested_runtime_input_mut_2(
                self.virtual_objects,
                f,
                ForEachSlotIterationMode::ForDeopt,
                Ptr::null(),
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let updated_f = move |mut node: Ptr<ValueNode>| {
            // DCHECK(!node->template Is<VirtualObject>());
            node = node.unwrap();
            let alloc_ = node.try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                let vobject = self.virtual_objects.find_allocated_with(alloc_);
                if !vobject.is_null() && (!alloc_.has_been_analysed() || alloc_.has_been_elided()) {
                    // visit_own_objects comes to it.
                    if vobject.belongs_to_one_frame() {
                        return;
                    }
                    vobject.for_each_nested_runtime_input_mut(
                        self.virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        Ptr::null(),
                    );
                    return;
                }
            }
            f(node);
        };
        match frame.type_() {
            FrameType::InterpretedFrame => {
                updated_f(frame.as_interpreted().closure());
                frame.as_interpreted().frame_state().for_each_value_3(
                    frame.as_interpreted().unit(),
                    move |node: Ptr<ValueNode>, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(frame.as_inlined_arguments().closure());
                let range = frame.as_inlined_arguments().arguments();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(*node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(frame.as_construct_stub().receiver());
                updated_f(frame.as_construct_stub().context());
            }
            FrameType::BuiltinContinuationFrame => {
                let range = frame.as_builtin_continuation().parameters();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(*node);
                }
                updated_f(frame.as_builtin_continuation().context());
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let updated_f = move |node: Ptr<Ptr<ValueNode>>| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node.m() = (*node).unwrap_and_update_use_count_for_deopt(self.virtual_objects.p());
            let alloc_ = (*node).try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                let vobject = self.virtual_objects.find_allocated_with(alloc_);
                if !vobject.is_null() && (!alloc_.has_been_analysed() || alloc_.has_been_elided()) {
                    // visit_own_objects comes to it.
                    if vobject.belongs_to_one_frame() {
                        return;
                    }
                    vobject.for_each_nested_runtime_input_mut_2(
                        self.virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        Ptr::null(),
                    );
                }
            }
        };
        match frame.type_() {
            FrameType::InterpretedFrame => {
                updated_f(frame.as_interpreted_mut().closure_mut());
                frame.as_interpreted_mut().frame_state().for_each_value_2(
                    frame.as_interpreted_mut().unit(),
                    move |node: Ptr<Ptr<ValueNode>>, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(frame.as_inlined_arguments_mut().closure_mut());
                let range = frame.as_inlined_arguments_mut().arguments();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(frame.as_construct_stub_mut().receiver_mut());
                updated_f(frame.as_construct_stub_mut().context_mut());
            }
            FrameType::BuiltinContinuationFrame => {
                let range = frame.as_builtin_continuation_mut().parameters();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(frame.as_builtin_continuation_mut().context_mut());
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame_3(
        &self,
        frame: Ptr<DeoptFrame>,
        f: impl Fn(Ptr<Ptr<ValueNode>>) + Copy,
    ) {
        let updated_f = move |node: Ptr<Ptr<ValueNode>>| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node.m() = (*node).unwrap_and_update_use_count_for_deopt(self.virtual_objects.p());
            let alloc_ = (*node).try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                let vobject = self.virtual_objects.find_allocated_with(alloc_);
                if !vobject.is_null() && (!alloc_.has_been_analysed() || alloc_.has_been_elided()) {
                    // visit_own_objects comes to it.
                    if vobject.belongs_to_one_frame() {
                        return;
                    }
                    vobject.for_each_nested_runtime_input_mut_3(
                        self.virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        Ptr::null(),
                    );
                    return;
                }
            }
            f(node);
        };
        match frame.type_() {
            FrameType::InterpretedFrame => {
                updated_f(frame.as_interpreted_mut().closure_mut());
                frame.as_interpreted_mut().frame_state().for_each_value_2(
                    frame.as_interpreted_mut().unit(),
                    move |node: Ptr<Ptr<ValueNode>>, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(frame.as_inlined_arguments_mut().closure_mut());
                let range = frame.as_inlined_arguments_mut().arguments();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(frame.as_construct_stub_mut().receiver_mut());
                updated_f(frame.as_construct_stub_mut().context_mut());
            }
            FrameType::BuiltinContinuationFrame => {
                let range = frame.as_builtin_continuation_mut().parameters();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(frame.as_builtin_continuation_mut().context_mut());
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame_2(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        let updated_f = move |node: Ptr<Ptr<ValueNode>>| {
            // DCHECK(!node->template Is<VirtualObject>());
            *node.m() = (*node).unwrap_and_update_use_count_for_deopt(self.virtual_objects.p());
            let alloc_ = (*node).try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                let vobject = self.virtual_objects.find_allocated_with(alloc_);
                if !vobject.is_null() && (!alloc_.has_been_analysed() || alloc_.has_been_elided()) {
                    // visit_own_objects comes to it.
                    if vobject.belongs_to_one_frame() {
                        return;
                    }
                    vobject.for_each_nested_runtime_input_mut(
                        self.virtual_objects,
                        f,
                        ForEachSlotIterationMode::ForDeopt,
                        Ptr::null(),
                    );
                    return;
                }
            }
            f(*node);
        };
        match frame.type_() {
            FrameType::InterpretedFrame => {
                updated_f(frame.as_interpreted_mut().closure_mut());
                frame.as_interpreted_mut().frame_state().for_each_value_2(
                    frame.as_interpreted_mut().unit(),
                    move |node: Ptr<Ptr<ValueNode>>, reg: Register| {
                        updated_f(node);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                updated_f(frame.as_inlined_arguments_mut().closure_mut());
                let range = frame.as_inlined_arguments_mut().arguments();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                updated_f(frame.as_construct_stub_mut().receiver_mut());
                updated_f(frame.as_construct_stub_mut().context_mut());
            }
            FrameType::BuiltinContinuationFrame => {
                let range = frame.as_builtin_continuation_mut().parameters();
                for node in rt::each(range.begin(), range.end()) {
                    updated_f(node);
                }
                updated_f(frame.as_builtin_continuation_mut().context_mut());
            }
        }
    }
}

pub trait VisitSingleFrame<T>: Sized {
    unsafe fn visit_single_frame(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<T>) + Copy);
}

pub trait ForEachNestedRuntimeInput<T>: Sized {
    unsafe fn for_each_nested_runtime_input(
        &self,
        virtual_objects: VirtualObjectList,
        f: impl Fn(Ptr<T>) + Copy,
        mode: ForEachSlotIterationMode,
        ancestors: Ptr<VirtualObjectAncestors>,
    );
}

impl<DeoptInfoT: Copy> VisitSingleFrame<Ptr<ValueNode>> for DeoptInfoVisitor<DeoptInfoT> {
    #[inline(always)]
    unsafe fn visit_single_frame(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<Ptr<ValueNode>>) + Copy) {
        DeoptInfoVisitor::<DeoptInfoT>::visit_single_frame_deopt_frame_3(self, frame, f)
    }
}

impl<DeoptInfoT: Copy> VisitSingleFrame<ValueNode> for DeoptInfoVisitor<DeoptInfoT> {
    #[inline(always)]
    unsafe fn visit_single_frame(&self, frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
        DeoptInfoVisitor::<DeoptInfoT>::visit_single_frame_deopt_frame_2(self, frame, f)
    }
}

impl EagerDeoptInfo {
    pub unsafe fn for_each_input_closure(&self, f: impl Fn(Ptr<ValueNode>) + Copy) {
        DeoptInfoVisitor::<Self>::for_eager_2(self.p(), f);
    }

    pub unsafe fn for_each_input<T: Copy>(&self, f: impl Fn(Ptr<T>) + Copy)
    where
        DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
        VirtualObject: ForEachNestedRuntimeInput<T>,
    {
        DeoptInfoVisitor::<Self>::for_eager::<T>(self.p(), f);
    }

    pub unsafe fn for_each_input_closure_2(&self, f: impl Fn(Ptr<ValueNode>) + Copy) {
        DeoptInfoVisitor::<Self>::for_eager_const(self.p(), f);
    }
}

impl LazyDeoptInfo {
    pub unsafe fn for_each_input_closure(&self, f: impl Fn(Ptr<ValueNode>) + Copy) {
        DeoptInfoVisitor::<Self>::for_lazy_2(self.p(), f);
    }

    pub unsafe fn for_each_input<T: Copy>(&self, f: impl Fn(Ptr<T>) + Copy)
    where
        DeoptInfoVisitor<Self>: VisitSingleFrame<T>,
        VirtualObject: ForEachNestedRuntimeInput<T>,
    {
        DeoptInfoVisitor::<Self>::for_lazy::<T>(self.p(), f);
    }

    pub unsafe fn for_each_input_closure_2(&self, f: impl Fn(Ptr<ValueNode>) + Copy) {
        DeoptInfoVisitor::<Self>::for_lazy_const(self.p(), f);
    }
}

impl EagerDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(&self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        self.for_each_input_closure(|_: Ptr<ValueNode>| {});
    }
}

impl LazyDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(&self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        self.for_each_input_closure(|_: Ptr<ValueNode>| {});
    }
}

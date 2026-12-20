// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimized-frame-info.cc, src/deoptimizer/deoptimized-frame-info.h

use crate::lib::__vector::vector::vector_Handle_Object;
use crate::src::base::logging::V8_Fatal;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::hole::OptimizedOut;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn GetValueForDebugger(mut it: TranslatedFrame_iterator, isolate: *mut Isolate) -> Handle<Object> {
    if TranslatedValue::GetRawValue(TranslatedFrame_iterator::op_arrow(&raw mut it))
        .base
        .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).arguments_marker().base.base.base)
        && !TranslatedValue::IsMaterializableByDebugger(TranslatedFrame_iterator::op_arrow(&raw mut it))
    {
        return Handle::<Object>::new_T_172::<OptimizedOut>(FactoryBase::<Factory>::internal_optimized_out_aef14(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(&raw mut it))
}

impl DeoptimizedFrameInfo {
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut TranslatedState,
        frame_it: *mut TranslatedFrame,
        isolate: *mut Isolate,
    ) {
        (*this).context_ = Handle::<Object>::new();
        (*this).parameters_ = vector_Handle_Object::new();
        (*this).expression_stack_ = vector_Handle_Object::new();
        let parameter_count = BytecodeArray::parameter_count_without_receiver(
            TranslatedFrame::bytecode_array(frame_it).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) as i32;
        let mut stack_it = TranslatedFrame::begin(frame_it);
        // Get the function. Note that this might materialize the function.
        // In case the debugger mutates this value, we should deoptimize
        // the function and remember the value in the materialized value store.
        TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0); // Skip the function.
        TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0); // Skip the receiver.
        vector_Handle_Object::__Cr_resize_usize_ae38b(&raw mut (*this).parameters_, parameter_count as usize);
        for i in 0..parameter_count {
            let parameter = GetValueForDebugger(stack_it, isolate);
            Self::SetParameter(this, i, parameter);
            TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0);
        }
        // Get the context.
        (*this).context_ = GetValueForDebugger(stack_it, isolate);
        TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0);
        // Get the expression stack.
        let stack_height = TranslatedFrame::height(frame_it) as i32; // Accumulator *not* included.
        vector_Handle_Object::__Cr_resize_usize_ae38b(&raw mut (*this).expression_stack_, stack_height as usize);
        for i in 0..stack_height {
            let expression = GetValueForDebugger(stack_it, isolate);
            Self::SetExpression(this, i, expression);
            TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0);
        }
        TranslatedFrame_iterator::op_post_inc(&raw mut stack_it, 0); // Skip the accumulator.
        rt::check!(stack_it.op_eq(TranslatedFrame::end(frame_it)), V8_Fatal, c"stack_it == frame_it->end()");
    }
}

/// Class used to represent an unoptimized frame when the debugger
/// needs to inspect a frame that is part of an optimized frame. The
/// internally used FrameDescription objects are not GC safe so for use
/// by the debugger frame information is copied to an object of this type.
/// Represents parameters in unadapted form so their number might mismatch
/// formal parameter count.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizedFrameInfo {
    pub context_: Handle<Object>,
    pub parameters_: vector_Handle_Object,
    pub expression_stack_: vector_Handle_Object,
}

impl DeoptimizedFrameInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Handle_Object::__Cr_dtor_6810b(&raw mut (*this).expression_stack_);
        vector_Handle_Object::__Cr_dtor_6810b(&raw mut (*this).parameters_);
    }

    /// Get the frame context.
    #[inline]
    pub unsafe fn GetContext(this: *mut Self) -> Handle<Object> { (*this).context_ }

    /// Get an incoming argument.
    #[inline]
    pub unsafe fn GetParameter(this: *mut Self, index: i32) -> Handle<Object> {
        rt::check!(
            0 <= index && index < Self::parameters_count(this),
            V8_Fatal,
            c"0 <= index && index < parameters_count()"
        );
        *vector_Handle_Object::op_index(&raw mut (*this).parameters_, index as usize)
    }

    /// Get an expression from the expression stack.
    #[inline]
    pub unsafe fn GetExpression(this: *mut Self, index: i32) -> Handle<Object> {
        rt::check!(
            0 <= index && index < Self::expression_count(this),
            V8_Fatal,
            c"0 <= index && index < expression_count()"
        );
        *vector_Handle_Object::op_index(&raw mut (*this).expression_stack_, index as usize)
    }

    /// Return the number of incoming arguments.
    #[inline]
    pub unsafe fn parameters_count(this: *mut Self) -> i32 {
        vector_Handle_Object::size(&raw const (*this).parameters_) as i32
    }

    /// Return the height of the expression stack.
    #[inline]
    pub unsafe fn expression_count(this: *mut Self) -> i32 {
        vector_Handle_Object::size(&raw const (*this).expression_stack_) as i32
    }

    /// Set an incoming argument.
    #[inline]
    pub unsafe fn SetParameter(this: *mut Self, index: i32, obj: Handle<Object>) {
        *vector_Handle_Object::op_index(&raw mut (*this).parameters_, index as usize) = obj;
    }

    /// Set an expression on the expression stack.
    #[inline]
    pub unsafe fn SetExpression(this: *mut Self, index: i32, obj: Handle<Object>) {
        *vector_Handle_Object::op_index(&raw mut (*this).expression_stack_, index as usize) = obj;
    }
}

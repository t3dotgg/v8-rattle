// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimized-frame-info.cc, src/deoptimizer/deoptimized-frame-info.h

use crate::lib::memory::Destroy;
use crate::lib::vector::VectorObjectHandle;
use crate::src::base::logging::check;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrameIterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::deoptimizer::translated_state::TranslatedFrameKind};

/// Class used to represent an unoptimized frame when the debugger
/// needs to inspect a frame that is part of an optimized frame. The
/// internally used FrameDescription objects are not GC safe so for use
/// by the debugger frame information is copied to an object of this type.
/// Represents parameters in unadapted form so their number might mismatch
/// formal parameter count.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizedFrameInfo {
    pub context: Handle<Object>,
    pub parameters: VectorObjectHandle,
    pub expression_stack: VectorObjectHandle,
}

impl DeoptimizedFrameInfo {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorObjectHandle::destroy(&raw mut (*this).expression_stack);
        VectorObjectHandle::destroy(&raw mut (*this).parameters);
    }
}

rt::forward!(DeoptimizedFrameInfo as Destroy: destroy(this: *mut Self) = Self::destroy);

impl DeoptimizedFrameInfo {
    /// Get the frame context.
    #[inline]
    pub unsafe fn get_context(this: *mut Self) -> Handle<Object> { (*this).context }

    /// Get an incoming argument.
    #[inline]
    pub unsafe fn get_parameter(this: *mut Self, index: i32) -> Handle<Object> {
        check!(0 <= index && index < Self::parameters_count(this), c"0 <= index && index < parameters_count()");
        *VectorObjectHandle::index_mut(&raw mut (*this).parameters, index as usize)
    }

    /// Get an expression from the expression stack.
    #[inline]
    pub unsafe fn get_expression(this: *mut Self, index: i32) -> Handle<Object> {
        check!(0 <= index && index < Self::expression_count(this), c"0 <= index && index < expression_count()");
        *VectorObjectHandle::index_mut(&raw mut (*this).expression_stack, index as usize)
    }

    /// Return the number of incoming arguments.
    #[inline]
    pub unsafe fn parameters_count(this: *mut Self) -> i32 {
        VectorObjectHandle::size(&raw const (*this).parameters) as i32
    }

    /// Return the height of the expression stack.
    #[inline]
    pub unsafe fn expression_count(this: *mut Self) -> i32 {
        VectorObjectHandle::size(&raw const (*this).expression_stack) as i32
    }

    /// Set an incoming argument.
    #[inline]
    pub unsafe fn set_parameter(this: *mut Self, index: i32, obj: Handle<Object>) {
        rt::dcheck!(0 <= index && index < Self::parameters_count(this));
        *VectorObjectHandle::index_mut(&raw mut (*this).parameters, index as usize) = obj;
    }

    /// Set an expression on the expression stack.
    #[inline]
    pub unsafe fn set_expression(this: *mut Self, index: i32, obj: Handle<Object>) {
        rt::dcheck!(0 <= index && index < Self::expression_count(this));
        *VectorObjectHandle::index_mut(&raw mut (*this).expression_stack, index as usize) = obj;
    }
}

pub unsafe fn get_value_for_debugger(mut it: TranslatedFrameIterator, isolate: *mut Isolate) -> Handle<Object> {
    if TranslatedValue::get_raw_value(TranslatedFrameIterator::arrow_mut(&raw mut it))
        .base
        .eq(ReadOnlyRoots::from_isolate(isolate).arguments_marker().base.base.base)
        && !TranslatedValue::is_materializable_by_debugger(TranslatedFrameIterator::arrow_mut(&raw mut it))
    {
        return Handle::from_handle(FactoryBase::optimized_out::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    TranslatedValue::get_value(TranslatedFrameIterator::arrow_mut(&raw mut it))
}

impl DeoptimizedFrameInfo {
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut TranslatedState,
        frame_it: *mut TranslatedFrame,
        isolate: *mut Isolate,
    ) {
        (*this).context = Handle::new();
        (*this).parameters = VectorObjectHandle::new();
        (*this).expression_stack = VectorObjectHandle::new();
        let parameter_count = BytecodeArray::parameter_count_without_receiver(
            TranslatedFrame::bytecode_array(frame_it).arrow().arrow().arrow(),
        ) as i32;
        let mut stack_it = TranslatedFrame::begin(frame_it);
        // Get the function. Note that this might materialize the function.
        // In case the debugger mutates this value, we should deoptimize
        // the function and remember the value in the materialized value store.
        // DCHECK_EQ(parameter_count, Cast<JSFunction>(stack_it->GetValue()) ->shared()
        //     ->internal_formal_parameter_count_without_receiver());
        TranslatedFrameIterator::post_inc(&raw mut stack_it, 0); // Skip the function.
        TranslatedFrameIterator::post_inc(&raw mut stack_it, 0); // Skip the receiver.
        rt::dcheck!(matches!(TranslatedFrame::kind(frame_it), TranslatedFrameKind::UnoptimizedFunction));
        VectorObjectHandle::resize(&raw mut (*this).parameters, parameter_count as usize);
        for i in 0..parameter_count {
            let parameter = get_value_for_debugger(stack_it, isolate);
            Self::set_parameter(this, i, parameter);
            TranslatedFrameIterator::post_inc(&raw mut stack_it, 0);
        }
        // Get the context.
        (*this).context = get_value_for_debugger(stack_it, isolate);
        TranslatedFrameIterator::post_inc(&raw mut stack_it, 0);
        // Get the expression stack.
        rt::dcheck!(matches!(TranslatedFrame::kind(frame_it), TranslatedFrameKind::UnoptimizedFunction));
        let stack_height = TranslatedFrame::height(frame_it) as i32; // Accumulator *not* included.
        VectorObjectHandle::resize(&raw mut (*this).expression_stack, stack_height as usize);
        for i in 0..stack_height {
            let expression = get_value_for_debugger(stack_it, isolate);
            Self::set_expression(this, i, expression);
            TranslatedFrameIterator::post_inc(&raw mut stack_it, 0);
        }
        rt::dcheck!(matches!(TranslatedFrame::kind(frame_it), TranslatedFrameKind::UnoptimizedFunction));
        TranslatedFrameIterator::post_inc(&raw mut stack_it, 0); // Skip the accumulator.
        check!(stack_it.eq(TranslatedFrame::end(frame_it)), c"stack_it == frame_it->end()");
    }
}

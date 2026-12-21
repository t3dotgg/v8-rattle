// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimized-frame-info.cc, src/deoptimizer/deoptimized-frame-info.h

use crate::lib::vector::VectorObjectHandle;
use crate::src::base::logging::check;
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedFrameIterator, TranslatedState};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn destroy(&self) {
        self.expression_stack.destroy();
        self.parameters.destroy();
    }

    /// Get the frame context.
    #[inline]
    pub unsafe fn get_context(&self) -> Handle<Object> { self.context }

    /// Get an incoming argument.
    #[inline]
    pub unsafe fn get_parameter(&self, index: i32) -> Handle<Object> {
        check!(0 <= index && index < self.parameters_count(), c"0 <= index && index < parameters_count()");
        *self.parameters.index_mut(index as usize)
    }

    /// Get an expression from the expression stack.
    #[inline]
    pub unsafe fn get_expression(&self, index: i32) -> Handle<Object> {
        check!(0 <= index && index < self.expression_count(), c"0 <= index && index < expression_count()");
        *self.expression_stack.index_mut(index as usize)
    }

    /// Return the number of incoming arguments.
    #[inline]
    pub unsafe fn parameters_count(&self) -> i32 { self.parameters.size() as i32 }

    /// Return the height of the expression stack.
    #[inline]
    pub unsafe fn expression_count(&self) -> i32 { self.expression_stack.size() as i32 }

    /// Set an incoming argument.
    #[inline]
    pub unsafe fn set_parameter(&self, index: i32, obj: Handle<Object>) {
        rt::dcheck!(0 <= index && index < self.parameters_count());
        *self.parameters.index_mut(index as usize).m() = obj;
    }

    /// Set an expression on the expression stack.
    #[inline]
    pub unsafe fn set_expression(&self, index: i32, obj: Handle<Object>) {
        rt::dcheck!(0 <= index && index < self.expression_count());
        *self.expression_stack.index_mut(index as usize).m() = obj;
    }
}

pub unsafe fn get_value_for_debugger(it: TranslatedFrameIterator, isolate: Ptr<Isolate>) -> Handle<Object> {
    if it.arrow_mut().get_raw_value().eq(ReadOnlyRoots::from_isolate(isolate).arguments_marker().base.base.base)
        && !it.arrow_mut().is_materializable_by_debugger()
    {
        return Handle::from_handle(isolate.factory().optimized_out());
    }
    it.arrow_mut().get_value()
}

impl DeoptimizedFrameInfo {
    pub unsafe fn construct(&self, state: Ptr<TranslatedState>, frame_it: Ptr<TranslatedFrame>, isolate: Ptr<Isolate>) {
        self.m().context = Handle::<Object>::new();
        self.m().parameters = VectorObjectHandle::new();
        self.m().expression_stack = VectorObjectHandle::new();
        let parameter_count = frame_it.bytecode_array().parameter_count_without_receiver() as i32;
        let stack_it = frame_it.begin();
        // Get the function. Note that this might materialize the function.
        // In case the debugger mutates this value, we should deoptimize
        // the function and remember the value in the materialized value store.
        // DCHECK_EQ(parameter_count, Cast<JSFunction>(stack_it->GetValue()) ->shared()
        //     ->internal_formal_parameter_count_without_receiver());
        stack_it.post_inc(0); // Skip the function.
        stack_it.post_inc(0); // Skip the receiver.
        rt::dcheck!(matches!(frame_it.kind(), TranslatedFrameKind::UnoptimizedFunction));
        self.parameters.resize(parameter_count as usize);
        for i in 0..parameter_count {
            let parameter = get_value_for_debugger(stack_it, isolate);
            self.set_parameter(i, parameter);
            stack_it.post_inc(0);
        }
        // Get the context.
        self.m().context = get_value_for_debugger(stack_it, isolate);
        stack_it.post_inc(0);
        // Get the expression stack.
        rt::dcheck!(matches!(frame_it.kind(), TranslatedFrameKind::UnoptimizedFunction));
        let stack_height = frame_it.height() as i32; // Accumulator *not* included.
        self.expression_stack.resize(stack_height as usize);
        for i in 0..stack_height {
            let expression = get_value_for_debugger(stack_it, isolate);
            self.set_expression(i, expression);
            stack_it.post_inc(0);
        }
        rt::dcheck!(matches!(frame_it.kind(), TranslatedFrameKind::UnoptimizedFunction));
        stack_it.post_inc(0); // Skip the accumulator.
        check!(stack_it.eq(frame_it.end()), c"stack_it == frame_it->end()");
    }
}

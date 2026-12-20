// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-futex.cc

use crate::src::base::logging::{check, check_eq_2, check_lt_3, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::EXTERNAL_INT32_ARRAY;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::futex_emulation::FutexEmulation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::numbers::conversions::number_to_size;
use crate::src::objects::casting::cast;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// Implement Futex API for SharedArrayBuffers as defined in the
// SharedArrayBuffer draft spec, found here:
// https://github.com/tc39/ecmascript_sharedmem

pub unsafe fn runtime_atomics_num_waiters_for_testing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_num_waiters_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_num_waiters_for_testing_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let sta = DirectHandle::from_handle(args.at::<JSTypedArray>(0));
    let index = number_to_size(args.index(1));
    check!(
        !JSArrayBufferView::was_detached(sta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!sta->WasDetached()"
    );
    rt::check!(
        *SharedFlag::to_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate).arrow().arrow()
        )),
        v8_fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    check_lt_3!(index, JSTypedArray::get_length(sta.arrow().arrow().arrow()), c"index < sta->GetLength()");
    check_eq_2!(
        JSTypedArray::type_(sta.arrow().arrow().arrow()),
        EXTERNAL_INT32_ARRAY,
        c"sta->type() == kExternalInt32Array"
    );
    let array_buffer = DirectHandle::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
    let addr = (index << 2)
        .wrapping_add(JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView));
    TaggedObject::from_tagged_impl(
        Smi::from_int(FutexEmulation::num_waiters_for_testing(array_buffer.deref(), addr)).base,
    )
}

pub unsafe fn runtime_atomics_num_unresolved_async_promises_for_testing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_num_unresolved_async_promises_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_num_unresolved_async_promises_for_testing_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let sta = DirectHandle::from_handle(args.at::<JSTypedArray>(0));
    let index = number_to_size(args.index(1));
    check!(
        !JSArrayBufferView::was_detached(sta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!sta->WasDetached()"
    );
    rt::check!(
        *SharedFlag::to_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate).arrow().arrow()
        )),
        v8_fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    check_lt_3!(index, JSTypedArray::get_length(sta.arrow().arrow().arrow()), c"index < sta->GetLength()");
    check_eq_2!(
        JSTypedArray::type_(sta.arrow().arrow().arrow()),
        EXTERNAL_INT32_ARRAY,
        c"sta->type() == kExternalInt32Array"
    );
    let array_buffer = DirectHandle::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
    let addr = (index << 2)
        .wrapping_add(JSArrayBufferView::byte_offset(sta.arrow().arrow().arrow() as *const JSArrayBufferView));
    TaggedObject::from_tagged_impl(
        Smi::from_int(FutexEmulation::num_unresolved_async_promises_for_testing(array_buffer.deref(), addr)).base,
    )
}

pub unsafe fn runtime_set_allow_atomics_wait(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_allow_atomics_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_allow_atomics_wait_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let set = Boolean::to_bool(cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).arrow(), isolate);
    Isolate::set_allow_atomics_wait(isolate, set);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

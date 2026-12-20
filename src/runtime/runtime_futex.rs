// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-futex.cc

use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check, check_lt_3, cmp_eq_impl_12, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ArgumentsType, EXTERNAL_INT32_ARRAY};
use crate::src::execution::arguments::Arguments;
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

// Implement Futex API for SharedArrayBuffers as defined in the
// SharedArrayBuffer draft spec, found here:
// https://github.com/tc39/ecmascript_sharedmem

pub unsafe fn runtime_atomics_num_waiters_for_testing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_num_waiters_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_num_waiters_for_testing_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    let index = number_to_size(args.index(1));
    check!(
        !JSArrayBufferView::was_detached(sta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!sta->WasDetached()"
    );
    rt::check!(
        *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
            JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate).arrow().arrow()
        )),
        v8_fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    check_lt_3!(index, JSTypedArray::get_length(sta.arrow().arrow().arrow()), c"index < sta->GetLength()");
    let _cmp = cmp_eq_impl_12(JSTypedArray::type_(sta.arrow().arrow().arrow()), EXTERNAL_INT32_ARRAY);
    rt::check!(_cmp, v8_fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer =
        DirectHandle::<JSArrayBuffer>::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_num_unresolved_async_promises_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_num_unresolved_async_promises_for_testing_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    let index = number_to_size(args.index(1));
    check!(
        !JSArrayBufferView::was_detached(sta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!sta->WasDetached()"
    );
    rt::check!(
        *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
            JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate).arrow().arrow()
        )),
        v8_fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    check_lt_3!(index, JSTypedArray::get_length(sta.arrow().arrow().arrow()), c"index < sta->GetLength()");
    let _cmp = cmp_eq_impl_12(JSTypedArray::type_(sta.arrow().arrow().arrow()), EXTERNAL_INT32_ARRAY);
    rt::check!(_cmp, v8_fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer =
        DirectHandle::<JSArrayBuffer>::from_handle(JSTypedArray::get_buffer(sta.arrow().arrow().arrow(), isolate));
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_set_allow_atomics_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_allow_atomics_wait_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let set = Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    Isolate::set_allow_atomics_wait(isolate, set);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

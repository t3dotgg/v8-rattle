// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-futex.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::kExternalInt32Array;
use crate::src::copies::base::logging::CmpEQImpl_3948;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::futex_emulation::FutexEmulation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_JSArrayBuffer, DirectHandle_JSTypedArray, HandleScope};
use crate::src::numbers::conversions::NumberToSize;
use crate::src::objects::casting::Cast_Boolean_Object_Tagged;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_AtomicsNumWaitersForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsNumWaitersForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsNumWaitersForTesting(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    let index = NumberToSize(RuntimeArguments::op_index(&raw const args, 1));
    rt::check!(
        !JSArrayBufferView::WasDetached(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
        V8_Fatal,
        c"!sta->WasDetached()"
    );
    rt::check!(
        *SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::GetBuffer(sta.op_arrow().op_arrow().op_arrow(), isolate).op_arrow().op_arrow()
        )),
        V8_Fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    let _cmp = CmpLTImpl_usize_usize(index, JSTypedArray::GetLength(sta.op_arrow().op_arrow().op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"index < sta->GetLength()");
    let _cmp = CmpEQImpl_3948(JSTypedArray::type_(sta.op_arrow().op_arrow().op_arrow()), kExternalInt32Array);
    rt::check!(_cmp, V8_Fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(JSTypedArray::GetBuffer(
        sta.op_arrow().op_arrow().op_arrow(),
        isolate,
    ));
    let addr: usize = (index << 2)
        .wrapping_add(JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView));
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(FutexEmulation::NumWaitersForTesting(array_buffer.op_deref(), addr)).base,
    )
}

pub unsafe fn Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    let index = NumberToSize(RuntimeArguments::op_index(&raw const args, 1));
    rt::check!(
        !JSArrayBufferView::WasDetached(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
        V8_Fatal,
        c"!sta->WasDetached()"
    );
    rt::check!(
        *SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::GetBuffer(sta.op_arrow().op_arrow().op_arrow(), isolate).op_arrow().op_arrow()
        )),
        V8_Fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    let _cmp = CmpLTImpl_usize_usize(index, JSTypedArray::GetLength(sta.op_arrow().op_arrow().op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"index < sta->GetLength()");
    let _cmp = CmpEQImpl_3948(JSTypedArray::type_(sta.op_arrow().op_arrow().op_arrow()), kExternalInt32Array);
    rt::check!(_cmp, V8_Fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(JSTypedArray::GetBuffer(
        sta.op_arrow().op_arrow().op_arrow(),
        isolate,
    ));
    let addr: usize = (index << 2)
        .wrapping_add(JSArrayBufferView::byte_offset(sta.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView));
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(FutexEmulation::NumUnresolvedAsyncPromisesForTesting(array_buffer.op_deref(), addr)).base,
    )
}

pub unsafe fn Runtime_SetAllowAtomicsWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetAllowAtomicsWait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetAllowAtomicsWait(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let set = Boolean::ToBool(
        Cast_Boolean_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug())
            .op_arrow(),
        isolate,
    );
    Isolate::set_allow_atomics_wait(isolate, set);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

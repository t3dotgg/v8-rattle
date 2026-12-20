// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-futex.cc

use crate::include::v8_source_location::SourceLocation;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::kExternalInt32Array;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::futex_emulation::FutexEmulation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::numbers::conversions::NumberToSize;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

// Implement Futex API for SharedArrayBuffers as defined in the
// SharedArrayBuffer draft spec, found here:
// https://github.com/tc39/ecmascript_sharedmem

pub unsafe fn Runtime_AtomicsNumWaitersForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsNumWaitersForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsNumWaitersForTesting(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(args.at::<JSTypedArray>(0));
    let index = NumberToSize(args.op_index(1));
    rt::check!(
        !JSArrayBufferView::WasDetached(
            sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!sta->WasDetached()"
    );
    rt::check!(
        *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::GetBuffer(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    let _cmp = CmpLTImpl_usize_usize(
        index,
        JSTypedArray::GetLength(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"index < sta->GetLength()");
    let _cmp = base_CmpEQImpl_T_T_424_cba87(
        JSTypedArray::type_(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        kExternalInt32Array,
    );
    rt::check!(_cmp, V8_Fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(JSTypedArray::GetBuffer(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ));
    let addr = (index << 2).wrapping_add(JSArrayBufferView::byte_offset(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(FutexEmulation::NumWaitersForTesting(array_buffer.internal_op_deref_const_6bcd5(), addr)).base,
    )
}

pub unsafe fn Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sta = DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(args.at::<JSTypedArray>(0));
    let index = NumberToSize(args.op_index(1));
    rt::check!(
        !JSArrayBufferView::WasDetached(
            sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!sta->WasDetached()"
    );
    rt::check!(
        *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            JSTypedArray::GetBuffer(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
                .internal_op_arrow_const_e867b()
                .op_arrow()
        )),
        V8_Fatal,
        c"sta->GetBuffer(isolate)->is_shared()"
    );
    let _cmp = CmpLTImpl_usize_usize(
        index,
        JSTypedArray::GetLength(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"index < sta->GetLength()");
    let _cmp = base_CmpEQImpl_T_T_424_cba87(
        JSTypedArray::type_(sta.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        kExternalInt32Array,
    );
    rt::check!(_cmp, V8_Fatal, c"sta->type() == kExternalInt32Array");
    let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(JSTypedArray::GetBuffer(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    ));
    let addr = (index << 2).wrapping_add(JSArrayBufferView::byte_offset(
        sta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(FutexEmulation::NumUnresolvedAsyncPromisesForTesting(
            array_buffer.internal_op_deref_const_6bcd5(),
            addr,
        ))
        .base,
    )
}

pub unsafe fn Runtime_SetAllowAtomicsWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetAllowAtomicsWait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetAllowAtomicsWait(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let set = Boolean::ToBool(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Boolean>(
            args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        isolate,
    );
    Isolate::set_allow_atomics_wait(isolate, set);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

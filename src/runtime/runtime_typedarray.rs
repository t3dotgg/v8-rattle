// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-typedarray.cc

use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{
    __Cr_sort_f32_ptr_fn_f32_ptr_f32_ptr_fn_946_4e824, __Cr_sort_f32_ptr_fn_f32_ptr_f32_ptr_fn_946_b34cb,
    __Cr_sort_f64_ptr_fn_f64_ptr_f64_ptr_fn_946_0bdb4, __Cr_sort_f64_ptr_fn_f64_ptr_f64_ptr_fn_946_e148b,
    __Cr_sort_i16_ptr_fn_i16_ptr_i16_ptr_fn_946_28be2, __Cr_sort_i16_ptr_fn_i16_ptr_i16_ptr_fn_946_ec186,
    __Cr_sort_i32_ptr_fn_i32_ptr_i32_ptr_fn_946_b97b4, __Cr_sort_i32_ptr_fn_i32_ptr_i32_ptr_fn_946_d4749,
    __Cr_sort_i8_ptr_fn_i8_ptr_i8_ptr_fn_946_3b68e, __Cr_sort_i8_ptr_fn_i8_ptr_i8_ptr_fn_946_f4578,
    __Cr_sort_isize_ptr_fn_isize_ptr_isize_ptr_fn_946_b7d79, __Cr_sort_isize_ptr_fn_isize_ptr_isize_ptr_fn_946_d3c7b,
    __Cr_sort_u32_ptr_fn_u32_ptr_u32_ptr_fn_946_8ad64, __Cr_sort_u32_ptr_fn_u32_ptr_u32_ptr_fn_946_bc259,
    __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_ab8da, __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_f22d3,
    __Cr_sort_usize_ptr_fn_usize_ptr_usize_ptr_fn_946_84cb8, __Cr_sort_usize_ptr_fn_usize_ptr_usize_ptr_fn_946_ad9d6,
    sort_UnalignedSlot_f32, sort_UnalignedSlot_f32_fn, sort_UnalignedSlot_f64, sort_UnalignedSlot_f64_fn,
    sort_UnalignedSlot_i16, sort_UnalignedSlot_i16_fn, sort_UnalignedSlot_i32, sort_UnalignedSlot_i32_fn,
    sort_UnalignedSlot_i8, sort_UnalignedSlot_i8_fn, sort_UnalignedSlot_isize, sort_UnalignedSlot_isize_fn,
    sort_UnalignedSlot_u16, sort_UnalignedSlot_u16_fn, sort_UnalignedSlot_u32, sort_UnalignedSlot_u32_fn,
    sort_UnalignedSlot_u8, sort_UnalignedSlot_u8_fn, sort_UnalignedSlot_usize, sort_UnalignedSlot_usize_fn,
    sort_f32_ptr, sort_f64_ptr, sort_i16_ptr, sort_i32_ptr, sort_i8_ptr, sort_isize_ptr, sort_u16_ptr, sort_u16_ptr_fn,
    sort_u32_ptr, sort_u8_ptr, sort_usize_ptr,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::Relaxed_Memcpy;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::common::globals::{
    allocation_type, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array, kExternalFloat32Array,
    kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array, kExternalUint16Array,
    kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray, kMaxRegularHeapObjectSize, kTaggedAligned,
    kTaggedSize,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_ByteArray, DirectHandle_JSAny, DirectHandle_JSArrayBuffer, DirectHandle_JSObject,
    DirectHandle_JSTypedArray, DirectHandle_Object, HandleScope,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::TryNumberToSize;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{Cast_JSArrayBuffer_06f5, Cast_JSArrayBuffer_6400, Cast_JSArrayBuffer_Object_Handle};
use crate::src::objects::elements::ElementsAccessor_vtable;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::heap_object::{IsJSArrayBuffer, IsJSArrayBuffer_Tagged_HeapObject};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize,
    UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize,
};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

pub unsafe fn Runtime_ArrayBufferDetach(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayBufferDetach(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayBufferDetach(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This runtime function is exposed in ClusterFuzz and as such has to
    // support arbitrary arguments.
    if args.length() < 1 || !IsJSArrayBuffer(RuntimeArguments::at_Object(&raw const args, 0).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kNotTypedArray)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = Cast_JSArrayBuffer_Object_Handle(
        RuntimeArguments::at_Object(&raw const args, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let kForceForWasmMemory: bool = false;
    if JSArrayBuffer::Detach(
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer),
        kForceForWasmMemory,
        DirectHandle_Object::new_Object(RuntimeArguments::atOrUndefined(&raw const args, isolate, 1)),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ArrayBufferSetDetachKey(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayBufferSetDetachKey(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayBufferSetDetachKey(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argument = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    // This runtime function is exposed in ClusterFuzz and as such has to
    // support arbitrary arguments.
    if !IsJSArrayBuffer(argument.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kNotTypedArray)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = Cast_JSArrayBuffer_06f5(argument, SourceLocation::CurrentIfDebug());
    if !JSArrayBuffer::is_detachable(array_buffer.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    JSArrayBuffer::SetDetachKey(array_buffer, key, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_TypedArrayCopyElements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TypedArrayCopyElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TypedArrayCopyElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    let source = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let mut length: usize = 0;
    rt::check!(
        TryNumberToSize(RuntimeArguments::op_index(&raw const args, 2), &raw mut length),
        V8_Fatal,
        c"TryNumberToSize(args[2], &length)"
    );
    let accessor = JSObject::GetElementsAccessor(&raw const (*target.op_arrow().op_arrow().op_arrow()).base.base.base);
    ((**(accessor as *const *const ElementsAccessor_vtable)).CopyElements_2)(
        accessor,
        isolate,
        rt::same_bytes(source),
        rt::same_bytes(DirectHandle_JSObject::new_JSTypedArray(target)),
        length,
        0,
    )
}

pub unsafe fn Runtime_TypedArrayGetBuffer(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TypedArrayGetBuffer(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TypedArrayGetBuffer(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        JSTypedArray::GetBuffer(holder.op_arrow().op_arrow().op_arrow(), isolate).op_deref().base.base,
    )
}

pub unsafe fn Runtime_GrowableSharedArrayBufferByteLength(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GrowableSharedArrayBufferByteLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GrowableSharedArrayBufferByteLength(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array_buffer =
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(RuntimeArguments::at_JSArrayBuffer(&raw const args, 0));
    let _cmp =
        CmpEQImpl_i32_usize(0, JSArrayBuffer::byte_length_unchecked(array_buffer.op_arrow().op_arrow().op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"0 == array_buffer->byte_length_unchecked()");
    let byte_length = BackingStore::byte_length(
        rt::scoped(JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().op_arrow().op_arrow())).0.op_arrow(),
        memory_order_relaxed,
    );
    let result =
        FactoryBase_Factory::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, byte_length);
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"GrowableSharedArrayBufferByteLength".as_ptr(), __size_: 35 },
    );
    result.op_deref().base
}

pub unsafe fn CompareNum_f64(x: f64, y: f64) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    } else {
        let _x = x;
        let _y = y;
        if x == 0.0 && x == y {
            // -0.0 is less than +0.0
            return signbit_void_f64(_x) && !signbit_void_f64(_y);
        } else if !isnan_f64(_x) && isnan_f64(_y) {
            // number is less than NaN
            return true;
        }
    }
    false
}

pub unsafe fn CompareNum_f32(x: f32, y: f32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    } else {
        let _x = x as f64;
        let _y = y as f64;
        if x == 0.0 && x == y {
            // -0.0 is less than +0.0
            return signbit_void_f64(_x) && !signbit_void_f64(_y);
        } else if !isnan_f64(_x) && isnan_f64(_y) {
            // number is less than NaN
            return true;
        }
    }
    false
}

pub unsafe fn CompareNum_i32(x: i32, y: i32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_isize(x: isize, y: isize) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_i16(x: i16, y: i16) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_i8(x: i8, y: i8) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_u8(x: u8, y: u8) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_u32(x: u32, y: u32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_usize(x: usize, y: usize) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn CompareNum_u16(x: u16, y: u16) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn LessThanFloat16RawBits(x: u16, y: u16) -> bool {
    CompareNum_f32(fp16_ieee_to_fp32_value(x), fp16_ieee_to_fp32_value(y))
}

pub unsafe fn Runtime_TypedArraySortFast(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TypedArraySortFast(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TypedArraySortFast(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Validation is handled in the Torque builtin.
    let array = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    if (*v8_flags.p()).multi_mapped_mock_allocator.to_bool() {
        // Sorting is meaningless with the mock allocator, and std::sort
        // might crash (because aliasing elements violate its assumptions).
        return Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base);
    }
    // After reading the byte length, avoid reading the bytelength or length
    // again. If the buffer is shared, it might have been grown by a
    // background thread. In that case we should ignore the new length and just
    // sort the old elements and write them into the beginning of the array.
    let byte_length = JSTypedArray::GetByteLength(array.op_arrow().op_arrow().op_arrow());
    rt::check!(
        IsJSArrayBuffer_Tagged_HeapObject(
            JSArrayBufferView::buffer(array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView).base
        ),
        V8_Fatal,
        c"IsJSArrayBuffer(array->buffer())"
    );
    let buffer = DirectHandle_JSArrayBuffer::new_Tagged_JSArrayBuffer(
        Cast_JSArrayBuffer_6400(
            JSArrayBufferView::buffer(array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let copy_data =
        *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(buffer.op_arrow().op_arrow().op_arrow()));
    let mut array_copy = DirectHandle_ByteArray::new();
    let mut offheap_copy = vector_u8::new();
    let _offheap_copy = rt::guard(&raw mut offheap_copy);
    let mut data_copy_ptr: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    if copy_data {
        if byte_length <= ByteArray::LengthFor(kMaxRegularHeapObjectSize) as usize {
            array_copy = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                byte_length as u32,
                allocation_type::kYoung,
                kTaggedAligned,
            ));
            data_copy_ptr = PrimitiveArrayBase_ByteArray_u8::begin(
                array_copy.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
            ) as *mut rt::c_void;
        } else {
            // Allocate copy in C++ heap.
            vector_u8::resize(&raw mut offheap_copy, byte_length);
            data_copy_ptr = vector_u8::op_index(&raw mut offheap_copy, 0) as *mut rt::c_void;
        }
        Relaxed_Memcpy(
            data_copy_ptr as *mut i8,
            JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *const i8,
            byte_length,
        );
    }
    // The type is not necessarily consistent with the byte_length we read (a
    // sandbox attacker might have changed it). The code below must handle it
    // gracefully.
    match JSTypedArray::type_(array.op_arrow().op_arrow().op_arrow()) {
        kExternalUint8Array => {
            let data: *mut u8 = if copy_data {
                data_copy_ptr as *mut u8
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut u8
            };
            let length = byte_length;
            if kExternalUint8Array == kExternalFloat64Array || kExternalUint8Array == kExternalFloat32Array {
                if align_of::<u8>() > kTaggedSize as usize {
                    sort_UnalignedSlot_u8_fn(
                        UnalignedSlot_u8::new_u8_ptr(data),
                        UnalignedSlot_u8::new_u8_ptr(data.add(length)),
                        Some(CompareNum_u8),
                    );
                } else {
                    __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_ab8da(data, data.add(length), Some(CompareNum_u8));
                }
            } else if kExternalUint8Array == kExternalFloat16Array {
                __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_f22d3(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<u8>() > kTaggedSize as usize {
                sort_UnalignedSlot_u8(
                    UnalignedSlot_u8::new_u8_ptr(data),
                    UnalignedSlot_u8::new_u8_ptr(data.add(length)),
                );
            } else {
                sort_u8_ptr(data, data.add(length));
            }
        }
        kExternalInt8Array => {
            let data: *mut i8 = if copy_data {
                data_copy_ptr as *mut i8
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut i8
            };
            let length = byte_length;
            if kExternalInt8Array == kExternalFloat64Array || kExternalInt8Array == kExternalFloat32Array {
                if align_of::<i8>() > kTaggedSize as usize {
                    sort_UnalignedSlot_i8_fn(
                        UnalignedSlot_i8::new_i8_ptr(data),
                        UnalignedSlot_i8::new_i8_ptr(data.add(length)),
                        Some(CompareNum_i8),
                    );
                } else {
                    __Cr_sort_i8_ptr_fn_i8_ptr_i8_ptr_fn_946_3b68e(data, data.add(length), Some(CompareNum_i8));
                }
            } else if kExternalInt8Array == kExternalFloat16Array {
                __Cr_sort_i8_ptr_fn_i8_ptr_i8_ptr_fn_946_f4578(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<i8>() > kTaggedSize as usize {
                sort_UnalignedSlot_i8(
                    UnalignedSlot_i8::new_i8_ptr(data),
                    UnalignedSlot_i8::new_i8_ptr(data.add(length)),
                );
            } else {
                sort_i8_ptr(data, data.add(length));
            }
        }
        kExternalUint16Array => {
            let data: *mut u16 = if copy_data {
                data_copy_ptr as *mut u16
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut u16
            };
            let length: usize = byte_length / size_of::<u16>();
            if kExternalUint16Array == kExternalFloat64Array || kExternalUint16Array == kExternalFloat32Array {
                if align_of::<u16>() > kTaggedSize as usize {
                    sort_UnalignedSlot_u16_fn(
                        UnalignedSlot_u16::new_u16_ptr(data),
                        UnalignedSlot_u16::new_u16_ptr(data.add(length)),
                        Some(CompareNum_u16),
                    );
                } else {
                    sort_u16_ptr_fn(data, data.add(length), Some(CompareNum_u16));
                }
            } else if kExternalUint16Array == kExternalFloat16Array {
                sort_u16_ptr_fn(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<u16>() > kTaggedSize as usize {
                sort_UnalignedSlot_u16(
                    UnalignedSlot_u16::new_u16_ptr(data),
                    UnalignedSlot_u16::new_u16_ptr(data.add(length)),
                );
            } else {
                sort_u16_ptr(data, data.add(length));
            }
        }
        kExternalInt16Array => {
            let data: *mut i16 = if copy_data {
                data_copy_ptr as *mut i16
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut i16
            };
            let length: usize = byte_length / size_of::<i16>();
            if kExternalInt16Array == kExternalFloat64Array || kExternalInt16Array == kExternalFloat32Array {
                if align_of::<i16>() > kTaggedSize as usize {
                    sort_UnalignedSlot_i16_fn(
                        UnalignedSlot_i16::new_i16_ptr(data),
                        UnalignedSlot_i16::new_i16_ptr(data.add(length)),
                        Some(CompareNum_i16),
                    );
                } else {
                    __Cr_sort_i16_ptr_fn_i16_ptr_i16_ptr_fn_946_ec186(data, data.add(length), Some(CompareNum_i16));
                }
            } else if kExternalInt16Array == kExternalFloat16Array {
                __Cr_sort_i16_ptr_fn_i16_ptr_i16_ptr_fn_946_28be2(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<i16>() > kTaggedSize as usize {
                sort_UnalignedSlot_i16(
                    UnalignedSlot_i16::new_i16_ptr(data),
                    UnalignedSlot_i16::new_i16_ptr(data.add(length)),
                );
            } else {
                sort_i16_ptr(data, data.add(length));
            }
        }
        kExternalUint32Array => {
            let data: *mut u32 = if copy_data {
                data_copy_ptr as *mut u32
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut u32
            };
            let length: usize = byte_length / size_of::<u32>();
            if kExternalUint32Array == kExternalFloat64Array || kExternalUint32Array == kExternalFloat32Array {
                if align_of::<u32>() > kTaggedSize as usize {
                    sort_UnalignedSlot_u32_fn(
                        UnalignedSlot_u32::new_u32_ptr(data),
                        UnalignedSlot_u32::new_u32_ptr(data.add(length)),
                        Some(CompareNum_u32),
                    );
                } else {
                    __Cr_sort_u32_ptr_fn_u32_ptr_u32_ptr_fn_946_8ad64(data, data.add(length), Some(CompareNum_u32));
                }
            } else if kExternalUint32Array == kExternalFloat16Array {
                __Cr_sort_u32_ptr_fn_u32_ptr_u32_ptr_fn_946_bc259(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<u32>() > kTaggedSize as usize {
                sort_UnalignedSlot_u32(
                    UnalignedSlot_u32::new_u32_ptr(data),
                    UnalignedSlot_u32::new_u32_ptr(data.add(length)),
                );
            } else {
                sort_u32_ptr(data, data.add(length));
            }
        }
        kExternalInt32Array => {
            let data: *mut i32 = if copy_data {
                data_copy_ptr as *mut i32
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut i32
            };
            let length: usize = byte_length / size_of::<i32>();
            if kExternalInt32Array == kExternalFloat64Array || kExternalInt32Array == kExternalFloat32Array {
                if align_of::<i32>() > kTaggedSize as usize {
                    sort_UnalignedSlot_i32_fn(
                        UnalignedSlot_i32::new_i32_ptr(data),
                        UnalignedSlot_i32::new_i32_ptr(data.add(length)),
                        Some(CompareNum_i32),
                    );
                } else {
                    __Cr_sort_i32_ptr_fn_i32_ptr_i32_ptr_fn_946_d4749(data, data.add(length), Some(CompareNum_i32));
                }
            } else if kExternalInt32Array == kExternalFloat16Array {
                __Cr_sort_i32_ptr_fn_i32_ptr_i32_ptr_fn_946_b97b4(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<i32>() > kTaggedSize as usize {
                sort_UnalignedSlot_i32(
                    UnalignedSlot_i32::new_i32_ptr(data),
                    UnalignedSlot_i32::new_i32_ptr(data.add(length)),
                );
            } else {
                sort_i32_ptr(data, data.add(length));
            }
        }
        kExternalBigUint64Array => {
            let data: *mut usize = if copy_data {
                data_copy_ptr as *mut usize
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut usize
            };
            let length: usize = byte_length / size_of::<usize>();
            if kExternalBigUint64Array == kExternalFloat64Array || kExternalBigUint64Array == kExternalFloat32Array {
                if align_of::<usize>() > kTaggedSize as usize {
                    sort_UnalignedSlot_usize_fn(
                        UnalignedSlot_usize::new_usize_ptr(data),
                        UnalignedSlot_usize::new_usize_ptr(data.add(length)),
                        Some(CompareNum_usize),
                    );
                } else {
                    __Cr_sort_usize_ptr_fn_usize_ptr_usize_ptr_fn_946_ad9d6(
                        data,
                        data.add(length),
                        Some(CompareNum_usize),
                    );
                }
            } else if kExternalBigUint64Array == kExternalFloat16Array {
                __Cr_sort_usize_ptr_fn_usize_ptr_usize_ptr_fn_946_84cb8(
                    data,
                    data.add(length),
                    Some(LessThanFloat16RawBits),
                );
            } else if align_of::<usize>() > kTaggedSize as usize {
                sort_UnalignedSlot_usize(
                    UnalignedSlot_usize::new_usize_ptr(data),
                    UnalignedSlot_usize::new_usize_ptr(data.add(length)),
                );
            } else {
                sort_usize_ptr(data, data.add(length));
            }
        }
        kExternalBigInt64Array => {
            let data: *mut isize = if copy_data {
                data_copy_ptr as *mut isize
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut isize
            };
            let length: usize = byte_length / size_of::<isize>();
            if kExternalBigInt64Array == kExternalFloat64Array || kExternalBigInt64Array == kExternalFloat32Array {
                if align_of::<isize>() > kTaggedSize as usize {
                    sort_UnalignedSlot_isize_fn(
                        UnalignedSlot_isize::new_isize_ptr(data),
                        UnalignedSlot_isize::new_isize_ptr(data.add(length)),
                        Some(CompareNum_isize),
                    );
                } else {
                    __Cr_sort_isize_ptr_fn_isize_ptr_isize_ptr_fn_946_d3c7b(
                        data,
                        data.add(length),
                        Some(CompareNum_isize),
                    );
                }
            } else if kExternalBigInt64Array == kExternalFloat16Array {
                __Cr_sort_isize_ptr_fn_isize_ptr_isize_ptr_fn_946_b7d79(
                    data,
                    data.add(length),
                    Some(LessThanFloat16RawBits),
                );
            } else if align_of::<isize>() > kTaggedSize as usize {
                sort_UnalignedSlot_isize(
                    UnalignedSlot_isize::new_isize_ptr(data),
                    UnalignedSlot_isize::new_isize_ptr(data.add(length)),
                );
            } else {
                sort_isize_ptr(data, data.add(length));
            }
        }
        kExternalUint8ClampedArray => {
            let data: *mut u8 = if copy_data {
                data_copy_ptr as *mut u8
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut u8
            };
            let length = byte_length;
            if kExternalUint8ClampedArray == kExternalFloat64Array
                || kExternalUint8ClampedArray == kExternalFloat32Array
            {
                if align_of::<u8>() > kTaggedSize as usize {
                    sort_UnalignedSlot_u8_fn(
                        UnalignedSlot_u8::new_u8_ptr(data),
                        UnalignedSlot_u8::new_u8_ptr(data.add(length)),
                        Some(CompareNum_u8),
                    );
                } else {
                    __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_ab8da(data, data.add(length), Some(CompareNum_u8));
                }
            } else if kExternalUint8ClampedArray == kExternalFloat16Array {
                __Cr_sort_u8_ptr_fn_u8_ptr_u8_ptr_fn_946_f22d3(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<u8>() > kTaggedSize as usize {
                sort_UnalignedSlot_u8(
                    UnalignedSlot_u8::new_u8_ptr(data),
                    UnalignedSlot_u8::new_u8_ptr(data.add(length)),
                );
            } else {
                sort_u8_ptr(data, data.add(length));
            }
        }
        kExternalFloat32Array => {
            let data: *mut f32 = if copy_data {
                data_copy_ptr as *mut f32
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut f32
            };
            let length: usize = byte_length / size_of::<f32>();
            if kExternalFloat32Array == kExternalFloat64Array || kExternalFloat32Array == kExternalFloat32Array {
                if align_of::<f32>() > kTaggedSize as usize {
                    sort_UnalignedSlot_f32_fn(
                        UnalignedSlot_f32::new_f32_ptr(data),
                        UnalignedSlot_f32::new_f32_ptr(data.add(length)),
                        Some(CompareNum_f32),
                    );
                } else {
                    __Cr_sort_f32_ptr_fn_f32_ptr_f32_ptr_fn_946_b34cb(data, data.add(length), Some(CompareNum_f32));
                }
            } else if kExternalFloat32Array == kExternalFloat16Array {
                __Cr_sort_f32_ptr_fn_f32_ptr_f32_ptr_fn_946_4e824(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<f32>() > kTaggedSize as usize {
                sort_UnalignedSlot_f32(
                    UnalignedSlot_f32::new_f32_ptr(data),
                    UnalignedSlot_f32::new_f32_ptr(data.add(length)),
                );
            } else {
                sort_f32_ptr(data, data.add(length));
            }
        }
        kExternalFloat64Array => {
            let data: *mut f64 = if copy_data {
                data_copy_ptr as *mut f64
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut f64
            };
            let length: usize = byte_length / size_of::<f64>();
            if kExternalFloat64Array == kExternalFloat64Array || kExternalFloat64Array == kExternalFloat32Array {
                if align_of::<f64>() > kTaggedSize as usize {
                    sort_UnalignedSlot_f64_fn(
                        UnalignedSlot_f64::new_f64_ptr(data),
                        UnalignedSlot_f64::new_f64_ptr(data.add(length)),
                        Some(CompareNum_f64),
                    );
                } else {
                    __Cr_sort_f64_ptr_fn_f64_ptr_f64_ptr_fn_946_0bdb4(data, data.add(length), Some(CompareNum_f64));
                }
            } else if kExternalFloat64Array == kExternalFloat16Array {
                __Cr_sort_f64_ptr_fn_f64_ptr_f64_ptr_fn_946_e148b(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<f64>() > kTaggedSize as usize {
                sort_UnalignedSlot_f64(
                    UnalignedSlot_f64::new_f64_ptr(data),
                    UnalignedSlot_f64::new_f64_ptr(data.add(length)),
                );
            } else {
                sort_f64_ptr(data, data.add(length));
            }
        }
        kExternalFloat16Array => {
            let data: *mut u16 = if copy_data {
                data_copy_ptr as *mut u16
            } else {
                JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut u16
            };
            let length: usize = byte_length / size_of::<u16>();
            if kExternalFloat16Array == kExternalFloat64Array || kExternalFloat16Array == kExternalFloat32Array {
                if align_of::<u16>() > kTaggedSize as usize {
                    sort_UnalignedSlot_u16_fn(
                        UnalignedSlot_u16::new_u16_ptr(data),
                        UnalignedSlot_u16::new_u16_ptr(data.add(length)),
                        Some(CompareNum_u16),
                    );
                } else {
                    sort_u16_ptr_fn(data, data.add(length), Some(CompareNum_u16));
                }
            } else if kExternalFloat16Array == kExternalFloat16Array {
                sort_u16_ptr_fn(data, data.add(length), Some(LessThanFloat16RawBits));
            } else if align_of::<u16>() > kTaggedSize as usize {
                sort_UnalignedSlot_u16(
                    UnalignedSlot_u16::new_u16_ptr(data),
                    UnalignedSlot_u16::new_u16_ptr(data.add(length)),
                );
            } else {
                sort_u16_ptr(data, data.add(length));
            }
        }
        _ => {}
    }
    if copy_data {
        Relaxed_Memcpy(
            JSTypedArray::DataPtr(array.op_arrow().op_arrow().op_arrow()) as *mut i8,
            data_copy_ptr as *const i8,
            byte_length,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
}

pub unsafe fn Runtime_TypedArraySet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TypedArraySet(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TypedArraySet(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSTypedArray::new_JSTypedArray(RuntimeArguments::at_JSTypedArray(&raw const args, 0));
    let source = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let mut length: usize = 0;
    rt::check!(
        TryNumberToSize(RuntimeArguments::op_index(&raw const args, 2), &raw mut length),
        V8_Fatal,
        c"TryNumberToSize(args[2], &length)"
    );
    let mut offset: usize = 0;
    rt::check!(
        TryNumberToSize(RuntimeArguments::op_index(&raw const args, 3), &raw mut offset),
        V8_Fatal,
        c"TryNumberToSize(args[3], &offset)"
    );
    let accessor = JSObject::GetElementsAccessor(&raw const (*target.op_arrow().op_arrow().op_arrow()).base.base.base);
    ((**(accessor as *const *const ElementsAccessor_vtable)).CopyElements_2)(
        accessor,
        isolate,
        rt::same_bytes(source),
        rt::same_bytes(DirectHandle_JSObject::new_JSTypedArray(target)),
        length,
        offset,
    )
}

pub unsafe fn Runtime_ArrayBufferMaxByteLength(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayBufferMaxByteLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayBufferMaxByteLength(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let this_1 = Isolate::array_buffer_allocator(isolate) as *const ArrayBuffer_Allocator;
    let heap_max: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, heap_max as f64)
        .op_deref()
        .base
}

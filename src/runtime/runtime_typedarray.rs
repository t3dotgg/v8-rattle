// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-typedarray.cc

use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::lib::algorithm::{UnwrapIterImplFalse, sort, sort_ptr, sort_with_comp, sort_with_comp_ptr};
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::math::isnan_f64;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmType;
use crate::opaque::SharedFlagTag;
use crate::src::base::atomicops::relaxed_memcpy;
use crate::src::base::logging::{check, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, ArgumentsType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY,
    EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY,
    EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY,
    EXTERNAL_UINT8_CLAMPED_ARRAY, MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::sort_i8;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::try_number_to_size;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::elements::ElementsAccessorVtable;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::heap_object::{is_js_array_buffer, is_js_array_buffer_heap_object};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::UnalignedSlot;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

pub unsafe fn runtime_array_buffer_detach(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_buffer_detach_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_buffer_detach_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This runtime function is exposed in ClusterFuzz and as such has to
    // support arbitrary arguments.
    if args.length() < 1 || !is_js_array_buffer(args.at::<Object>(0).deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::NotTypedArray).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = cast::<Handle<Object>, Handle<JSArrayBuffer>, JSArrayBuffer, Object>(args.at::<Object>(0));
    let force_for_wasm_memory = false;
    maybe_return!(
        JSArrayBuffer::detach(
            DirectHandle::<JSArrayBuffer>::from_handle(array_buffer),
            force_for_wasm_memory,
            DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1))
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_array_buffer_set_detach_key(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_buffer_set_detach_key_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_buffer_set_detach_key_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argument = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    // This runtime function is exposed in ClusterFuzz and as such has to
    // support arbitrary arguments.
    if !is_js_array_buffer(argument.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::NotTypedArray).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = cast::<DirectHandle<Object>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, Object>(argument);
    if !JSArrayBuffer::is_detachable(array_buffer.arrow().arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    JSArrayBuffer::set_detach_key_js_array_buffer(array_buffer, key, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_typed_array_copy_elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_typed_array_copy_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_copy_elements_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    let source = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let mut length: usize = 0;
    check!(try_number_to_size(args.index(2), &raw mut length), c"TryNumberToSize(args[2], &length)");
    let accessor = JSObject::get_elements_accessor(target.arrow().arrow().arrow() as *const JSObject);
    ((**(accessor as *const *const ElementsAccessorVtable)).copy_elements_2)(
        accessor,
        isolate,
        rt::same_bytes(source),
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(target)),
        length,
        0,
    )
}

pub unsafe fn runtime_typed_array_get_buffer(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_typed_array_get_buffer_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_get_buffer_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    TaggedObject::from_tagged_impl(JSTypedArray::get_buffer(holder.arrow().arrow().arrow(), isolate).deref().base.base)
}

pub unsafe fn runtime_growable_shared_array_buffer_byte_length(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_growable_shared_array_buffer_byte_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_growable_shared_array_buffer_byte_length_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array_buffer = DirectHandle::<JSArrayBuffer>::from_handle(args.at::<JSArrayBuffer>(0));
    let _cmp = cmp_eq_impl_i32_usize(0, JSArrayBuffer::byte_length_unchecked(array_buffer.arrow().arrow().arrow()));
    rt::check!(_cmp, v8_fatal, c"0 == array_buffer->byte_length_unchecked()");
    let byte_length = BackingStore::byte_length(
        rt::scoped(JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())).0.arrow(),
        MEMORY_ORDER_RELAXED,
    );
    let result = FactoryBase::<Factory>::new_number_from_size(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        byte_length,
    );
    synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
        __data: c"GrowableSharedArrayBufferByteLength".as_ptr(),
        __size: 35,
        _of: std::marker::PhantomData
    });
    result.deref_3().base
}

pub unsafe fn compare_num_f64(x: f64, y: f64) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    } else {
        let _x = x;
        let _y = y;
        if x == 0.0 && x == y {
            // -0.0 is less than +0.0
            return signbit_f64(_x) && !signbit_f64(_y);
        } else if !isnan_f64(_x) && isnan_f64(_y) {
            // number is less than NaN
            return true;
        }
    }
    false
}

pub unsafe fn compare_num_f32(x: f32, y: f32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    } else {
        let _x = x as f64;
        let _y = y as f64;
        if x == 0.0 && x == y {
            // -0.0 is less than +0.0
            return signbit_f64(_x) && !signbit_f64(_y);
        } else if !isnan_f64(_x) && isnan_f64(_y) {
            // number is less than NaN
            return true;
        }
    }
    false
}

pub unsafe fn compare_num_i32(x: i32, y: i32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_isize(x: isize, y: isize) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_i16(x: i16, y: i16) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_i8(x: i8, y: i8) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_u8(x: u8, y: u8) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_u32(x: u32, y: u32) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_usize(x: usize, y: usize) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn compare_num_u16(x: u16, y: u16) -> bool {
    if x < y {
        return true;
    } else if x > y {
        return false;
    }
    false
}

pub unsafe fn less_than_float16_raw_bits(x: u16, y: u16) -> bool {
    compare_num_f32(fp16_ieee_to_fp32_value(x), fp16_ieee_to_fp32_value(y))
}

pub unsafe fn runtime_typed_array_sort_fast(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_typed_array_sort_fast_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_sort_fast_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Validation is handled in the Torque builtin.
    let array = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    if (*V8_FLAGS.p()).multi_mapped_mock_allocator.to_bool() {
        // Sorting is meaningless with the mock allocator, and std::sort
        // might crash (because aliasing elements violate its assumptions).
        return TaggedObject::from_tagged_impl(array.deref().base.base);
    }
    // After reading the byte length, avoid reading the bytelength or length
    // again. If the buffer is shared, it might have been grown by a
    // background thread. In that case we should ignore the new length and just
    // sort the old elements and write them into the beginning of the array.
    let byte_length = JSTypedArray::get_byte_length(array.arrow().arrow().arrow());
    // In case of a SAB, the data is copied into temporary memory, as
    // std::sort might crash in case the underlying data is concurrently
    // modified while sorting.
    check!(
        is_js_array_buffer_heap_object(
            JSArrayBufferView::buffer(array.arrow().arrow().arrow() as *const JSArrayBufferView).base
        ),
        c"IsJSArrayBuffer(array->buffer())"
    );
    let buffer = DirectHandle::<JSArrayBuffer>::with_object(
        cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(JSArrayBufferView::buffer(
            array.arrow().arrow().arrow() as *const JSArrayBufferView,
        )),
        isolate,
    );
    let copy_data =
        *StrongAlias::<SharedFlagTag, bool>::value_2(&mut JSArrayBuffer::is_shared(buffer.arrow().arrow().arrow()));
    let mut array_copy = DirectHandle::<ByteArray>::new();
    rt::scoped!(VectorWasmType, offheap_copy = VectorWasmType::new());
    let mut data_copy_ptr: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    if copy_data {
        if byte_length <= ByteArray::length_for(MAX_REGULAR_HEAP_OBJECT_SIZE) as usize {
            array_copy = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Factory>::new_byte_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                byte_length as u32,
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            ));
            data_copy_ptr = <PrimitiveArrayBase<ByteArray, u8>>::begin(
                array_copy.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut rt::c_void;
        } else {
            // Allocate copy in C++ heap.
            VectorWasmType::resize_usize_4(&raw mut offheap_copy, byte_length);
            data_copy_ptr = VectorWasmType::index(&raw mut offheap_copy, 0) as *mut rt::c_void;
        }
        relaxed_memcpy(
            data_copy_ptr as *mut i8,
            JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *const i8,
            byte_length,
        );
    }
    // The type is not necessarily consistent with the byte_length we read (a
    // sandbox attacker might have changed it). The code below must handle it
    // gracefully.
    match JSTypedArray::type_(array.arrow().arrow().arrow()) {
        EXTERNAL_UINT8_ARRAY => {
            let data: *mut u8 = if copy_data {
                data_copy_ptr as *mut u8
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u8
            };
            let length = byte_length;
            if EXTERNAL_UINT8_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_UINT8_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<u8>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<u8>,
                        Option<unsafe fn(u8, u8) -> bool>,
                        UnalignedSlot<u8>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<u8>>,
                    >(
                        UnalignedSlot::<u8>::from_ptr(data),
                        UnalignedSlot::<u8>::from_ptr(data.add(length)),
                        Some(compare_num_u8),
                    );
                } else {
                    sort_with_comp_ptr::<u8, Option<unsafe fn(u8, u8) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_u8),
                    );
                }
            } else if EXTERNAL_UINT8_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<u8, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<u8>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<u8>, UnalignedSlot<u8>, UnwrapIterImplFalse<UnalignedSlot<u8>>>(
                    UnalignedSlot::<u8>::from_ptr(data),
                    UnalignedSlot::<u8>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<u8>(data, data.add(length));
            }
        }
        EXTERNAL_INT8_ARRAY => {
            let data: *mut i8 = if copy_data {
                data_copy_ptr as *mut i8
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut i8
            };
            let length = byte_length;
            if EXTERNAL_INT8_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_INT8_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<i8>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<i8>,
                        Option<unsafe fn(i8, i8) -> bool>,
                        UnalignedSlot<i8>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<i8>>,
                    >(
                        UnalignedSlot::<i8>::from_ptr(data),
                        UnalignedSlot::<i8>::from_ptr(data.add(length)),
                        Some(compare_num_i8),
                    );
                } else {
                    sort_with_comp_ptr::<i8, Option<unsafe fn(i8, i8) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_i8),
                    );
                }
            } else if EXTERNAL_INT8_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<i8, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<i8>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<i8>, UnalignedSlot<i8>, UnwrapIterImplFalse<UnalignedSlot<i8>>>(
                    UnalignedSlot::<i8>::from_ptr(data),
                    UnalignedSlot::<i8>::from_ptr(data.add(length)),
                );
            } else {
                sort_i8(data, data.add(length));
            }
        }
        EXTERNAL_UINT16_ARRAY => {
            let data: *mut u16 = if copy_data {
                data_copy_ptr as *mut u16
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u16
            };
            let length = byte_length / size_of::<u16>();
            if EXTERNAL_UINT16_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_UINT16_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<u16>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<u16>,
                        Option<unsafe fn(u16, u16) -> bool>,
                        UnalignedSlot<u16>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<u16>>,
                    >(
                        UnalignedSlot::<u16>::from_ptr(data),
                        UnalignedSlot::<u16>::from_ptr(data.add(length)),
                        Some(compare_num_u16),
                    );
                } else {
                    sort_with_comp_ptr::<u16, Option<unsafe fn(u16, u16) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_u16),
                    );
                }
            } else if EXTERNAL_UINT16_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<u16, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<u16>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<u16>, UnalignedSlot<u16>, UnwrapIterImplFalse<UnalignedSlot<u16>>>(
                    UnalignedSlot::<u16>::from_ptr(data),
                    UnalignedSlot::<u16>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<u16>(data, data.add(length));
            }
        }
        EXTERNAL_INT16_ARRAY => {
            let data: *mut i16 = if copy_data {
                data_copy_ptr as *mut i16
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut i16
            };
            let length = byte_length / size_of::<i16>();
            if EXTERNAL_INT16_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_INT16_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<i16>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<i16>,
                        Option<unsafe fn(i16, i16) -> bool>,
                        UnalignedSlot<i16>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<i16>>,
                    >(
                        UnalignedSlot::<i16>::from_ptr(data),
                        UnalignedSlot::<i16>::from_ptr(data.add(length)),
                        Some(compare_num_i16),
                    );
                } else {
                    sort_with_comp_ptr::<i16, Option<unsafe fn(i16, i16) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_i16),
                    );
                }
            } else if EXTERNAL_INT16_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<i16, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<i16>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<i16>, UnalignedSlot<i16>, UnwrapIterImplFalse<UnalignedSlot<i16>>>(
                    UnalignedSlot::<i16>::from_ptr(data),
                    UnalignedSlot::<i16>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<i16>(data, data.add(length));
            }
        }
        EXTERNAL_UINT32_ARRAY => {
            let data: *mut u32 = if copy_data {
                data_copy_ptr as *mut u32
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u32
            };
            let length = byte_length / size_of::<u32>();
            if EXTERNAL_UINT32_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_UINT32_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<u32>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<u32>,
                        Option<unsafe fn(u32, u32) -> bool>,
                        UnalignedSlot<u32>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<u32>>,
                    >(
                        UnalignedSlot::<u32>::from_ptr(data),
                        UnalignedSlot::<u32>::from_ptr(data.add(length)),
                        Some(compare_num_u32),
                    );
                } else {
                    sort_with_comp_ptr::<u32, Option<unsafe fn(u32, u32) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_u32),
                    );
                }
            } else if EXTERNAL_UINT32_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<u32, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<u32>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<u32>, UnalignedSlot<u32>, UnwrapIterImplFalse<UnalignedSlot<u32>>>(
                    UnalignedSlot::<u32>::from_ptr(data),
                    UnalignedSlot::<u32>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<u32>(data, data.add(length));
            }
        }
        EXTERNAL_INT32_ARRAY => {
            let data: *mut i32 = if copy_data {
                data_copy_ptr as *mut i32
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut i32
            };
            let length = byte_length / size_of::<i32>();
            if EXTERNAL_INT32_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_INT32_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<i32>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<i32>,
                        Option<unsafe fn(i32, i32) -> bool>,
                        UnalignedSlot<i32>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<i32>>,
                    >(
                        UnalignedSlot::<i32>::from_ptr(data),
                        UnalignedSlot::<i32>::from_ptr(data.add(length)),
                        Some(compare_num_i32),
                    );
                } else {
                    sort_with_comp_ptr::<i32, Option<unsafe fn(i32, i32) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_i32),
                    );
                }
            } else if EXTERNAL_INT32_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<i32, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<i32>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<i32>, UnalignedSlot<i32>, UnwrapIterImplFalse<UnalignedSlot<i32>>>(
                    UnalignedSlot::<i32>::from_ptr(data),
                    UnalignedSlot::<i32>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<i32>(data, data.add(length));
            }
        }
        EXTERNAL_BIG_UINT64_ARRAY => {
            let data: *mut usize = if copy_data {
                data_copy_ptr as *mut usize
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut usize
            };
            let length = byte_length / size_of::<usize>();
            if EXTERNAL_BIG_UINT64_ARRAY == EXTERNAL_FLOAT64_ARRAY
                || EXTERNAL_BIG_UINT64_ARRAY == EXTERNAL_FLOAT32_ARRAY
            {
                if align_of::<usize>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<usize>,
                        Option<unsafe fn(usize, usize) -> bool>,
                        UnalignedSlot<usize>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<usize>>,
                    >(
                        UnalignedSlot::<usize>::from_ptr(data),
                        UnalignedSlot::<usize>::from_ptr(data.add(length)),
                        Some(compare_num_usize),
                    );
                } else {
                    sort_with_comp_ptr::<usize, Option<unsafe fn(usize, usize) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_usize),
                    );
                }
            } else if EXTERNAL_BIG_UINT64_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<usize, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<usize>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<usize>, UnalignedSlot<usize>, UnwrapIterImplFalse<UnalignedSlot<usize>>>(
                    UnalignedSlot::<usize>::from_ptr(data),
                    UnalignedSlot::<usize>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<usize>(data, data.add(length));
            }
        }
        EXTERNAL_BIGINT64_ARRAY => {
            let data: *mut isize = if copy_data {
                data_copy_ptr as *mut isize
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut isize
            };
            let length = byte_length / size_of::<isize>();
            if EXTERNAL_BIGINT64_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_BIGINT64_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<isize>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<isize>,
                        Option<unsafe fn(isize, isize) -> bool>,
                        UnalignedSlot<isize>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<isize>>,
                    >(
                        UnalignedSlot::<isize>::from_ptr(data),
                        UnalignedSlot::<isize>::from_ptr(data.add(length)),
                        Some(compare_num_isize),
                    );
                } else {
                    sort_with_comp_ptr::<isize, Option<unsafe fn(isize, isize) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_isize),
                    );
                }
            } else if EXTERNAL_BIGINT64_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<isize, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<isize>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<isize>, UnalignedSlot<isize>, UnwrapIterImplFalse<UnalignedSlot<isize>>>(
                    UnalignedSlot::<isize>::from_ptr(data),
                    UnalignedSlot::<isize>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<isize>(data, data.add(length));
            }
        }
        EXTERNAL_UINT8_CLAMPED_ARRAY => {
            let data: *mut u8 = if copy_data {
                data_copy_ptr as *mut u8
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u8
            };
            let length = byte_length;
            if EXTERNAL_UINT8_CLAMPED_ARRAY == EXTERNAL_FLOAT64_ARRAY
                || EXTERNAL_UINT8_CLAMPED_ARRAY == EXTERNAL_FLOAT32_ARRAY
            {
                if align_of::<u8>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<u8>,
                        Option<unsafe fn(u8, u8) -> bool>,
                        UnalignedSlot<u8>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<u8>>,
                    >(
                        UnalignedSlot::<u8>::from_ptr(data),
                        UnalignedSlot::<u8>::from_ptr(data.add(length)),
                        Some(compare_num_u8),
                    );
                } else {
                    sort_with_comp_ptr::<u8, Option<unsafe fn(u8, u8) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_u8),
                    );
                }
            } else if EXTERNAL_UINT8_CLAMPED_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<u8, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<u8>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<u8>, UnalignedSlot<u8>, UnwrapIterImplFalse<UnalignedSlot<u8>>>(
                    UnalignedSlot::<u8>::from_ptr(data),
                    UnalignedSlot::<u8>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<u8>(data, data.add(length));
            }
        }
        EXTERNAL_FLOAT32_ARRAY => {
            let data: *mut f32 = if copy_data {
                data_copy_ptr as *mut f32
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut f32
            };
            let length = byte_length / size_of::<f32>();
            if EXTERNAL_FLOAT32_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_FLOAT32_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<f32>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<f32>,
                        Option<unsafe fn(f32, f32) -> bool>,
                        UnalignedSlot<f32>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<f32>>,
                    >(
                        UnalignedSlot::<f32>::from_ptr(data),
                        UnalignedSlot::<f32>::from_ptr(data.add(length)),
                        Some(compare_num_f32),
                    );
                } else {
                    sort_with_comp_ptr::<f32, Option<unsafe fn(f32, f32) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_f32),
                    );
                }
            } else if EXTERNAL_FLOAT32_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<f32, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<f32>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<f32>, UnalignedSlot<f32>, UnwrapIterImplFalse<UnalignedSlot<f32>>>(
                    UnalignedSlot::<f32>::from_ptr(data),
                    UnalignedSlot::<f32>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<f32>(data, data.add(length));
            }
        }
        EXTERNAL_FLOAT64_ARRAY => {
            let data: *mut f64 = if copy_data {
                data_copy_ptr as *mut f64
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut f64
            };
            let length = byte_length / size_of::<f64>();
            if EXTERNAL_FLOAT64_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_FLOAT64_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<f64>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<f64>,
                        Option<unsafe fn(f64, f64) -> bool>,
                        UnalignedSlot<f64>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<f64>>,
                    >(
                        UnalignedSlot::<f64>::from_ptr(data),
                        UnalignedSlot::<f64>::from_ptr(data.add(length)),
                        Some(compare_num_f64),
                    );
                } else {
                    sort_with_comp_ptr::<f64, Option<unsafe fn(f64, f64) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_f64),
                    );
                }
            } else if EXTERNAL_FLOAT64_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<f64, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<f64>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<f64>, UnalignedSlot<f64>, UnwrapIterImplFalse<UnalignedSlot<f64>>>(
                    UnalignedSlot::<f64>::from_ptr(data),
                    UnalignedSlot::<f64>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<f64>(data, data.add(length));
            }
        }
        EXTERNAL_FLOAT16_ARRAY => {
            let data: *mut u16 = if copy_data {
                data_copy_ptr as *mut u16
            } else {
                JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u16
            };
            let length = byte_length / size_of::<u16>();
            if EXTERNAL_FLOAT16_ARRAY == EXTERNAL_FLOAT64_ARRAY || EXTERNAL_FLOAT16_ARRAY == EXTERNAL_FLOAT32_ARRAY {
                if align_of::<u16>() > TAGGED_SIZE as usize {
                    sort_with_comp::<
                        UnalignedSlot<u16>,
                        Option<unsafe fn(u16, u16) -> bool>,
                        UnalignedSlot<u16>,
                        (),
                        UnwrapIterImplFalse<UnalignedSlot<u16>>,
                    >(
                        UnalignedSlot::<u16>::from_ptr(data),
                        UnalignedSlot::<u16>::from_ptr(data.add(length)),
                        Some(compare_num_u16),
                    );
                } else {
                    sort_with_comp_ptr::<u16, Option<unsafe fn(u16, u16) -> bool>>(
                        data,
                        data.add(length),
                        Some(compare_num_u16),
                    );
                }
            } else if EXTERNAL_FLOAT16_ARRAY == EXTERNAL_FLOAT16_ARRAY {
                sort_with_comp_ptr::<u16, Option<unsafe fn(u16, u16) -> bool>>(
                    data,
                    data.add(length),
                    Some(less_than_float16_raw_bits),
                );
            } else if align_of::<u16>() > TAGGED_SIZE as usize {
                sort::<UnalignedSlot<u16>, UnalignedSlot<u16>, UnwrapIterImplFalse<UnalignedSlot<u16>>>(
                    UnalignedSlot::<u16>::from_ptr(data),
                    UnalignedSlot::<u16>::from_ptr(data.add(length)),
                );
            } else {
                sort_ptr::<u16>(data, data.add(length));
            }
        }
        _ => {}
    }
    if copy_data {
        relaxed_memcpy(
            JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut i8,
            data_copy_ptr as *const i8,
            byte_length,
        );
    }
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_typed_array_set(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_typed_array_set_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typed_array_set_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSTypedArray>::from_handle(args.at::<JSTypedArray>(0));
    let source = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    let mut length: usize = 0;
    check!(try_number_to_size(args.index(2), &raw mut length), c"TryNumberToSize(args[2], &length)");
    let mut offset: usize = 0;
    check!(try_number_to_size(args.index(3), &raw mut offset), c"TryNumberToSize(args[3], &offset)");
    let accessor = JSObject::get_elements_accessor(target.arrow().arrow().arrow() as *const JSObject);
    ((**(accessor as *const *const ElementsAccessorVtable)).copy_elements_2)(
        accessor,
        isolate,
        rt::same_bytes(source),
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(target)),
        length,
        offset,
    )
}

pub unsafe fn runtime_array_buffer_max_byte_length(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_buffer_max_byte_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_buffer_max_byte_length_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = Isolate::array_buffer_allocator(isolate) as *const ArrayBufferAllocator;
    let heap_max: usize = ((**(object as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(object);
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, heap_max as f64)
        .deref_3()
        .base
}

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-dataview.cc

use crate::include::v8_array_buffer::ArrayBufferView;
use crate::opaque::{ResizableFlagTag, SharedFlagTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, throw_new_error_return_failure,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_array_buffer};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferViewBits, JSDataViewOrRabGsabDataView,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};

impl CppBuiltin {
    // -----------------------------------------------------------------------------
    // https://tc39.es/ecma262/#sec-dataview-objects

    /// https://tc39.es/ecma262/#sec-dataview-constructor
    pub unsafe fn DataViewConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // https://tc39.es/ecma262/#sec-dataview-objects

        // https://tc39.es/ecma262/#sec-dataview-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_data_view_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_data_view_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let method_name: *const i8 = c"DataView constructor".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConstructorNotFunction,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"DataView".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let new_target =
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        );
    let buffer = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let mut byte_offset = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut byte_length = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
    // 2. Perform ? RequireInternalSlot(buffer, [[ArrayBufferData]]).
    if !is_js_array_buffer(buffer.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::DataViewNotArrayBuffer)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = cast::<DirectHandle<Object>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, Object>(buffer);
    // 3. Let offset be ? ToIndex(byteOffset).
    assign_return_failure_on_exception!(
        &raw mut byte_offset,
        Object::to_index_direct_handle(isolate, byte_offset, MessageTemplate::InvalidOffset),
        isolate
    );
    let view_byte_offset: usize = rt::f64_to_usize(Object::number_value_object(byte_offset.deref_object()));
    // 4. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.arrow().arrow().arrow()) {
        throw_new_error_return_failure!(isolate, method_name);
    }
    // 5. Let bufferByteLength be ArrayBufferByteLength(buffer, SeqCst).
    let mut buffer_byte_length = JSArrayBuffer::get_byte_length(array_buffer.arrow().arrow().arrow());
    // 6. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidOffset,
                    byte_offset,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 7. Let bufferIsResizable be IsResizableArrayBuffer(buffer).
    // 8. Let byteLengthChecked be empty.
    // 9. If bufferIsResizable is true and byteLength is undefined, then
    //       a. Let viewByteLength be auto.
    // 10. Else if byteLength is undefined, then
    //       a. Let viewByteLength be bufferByteLength - offset.
    let mut length_tracking = false;
    let view_byte_length: usize;
    if is_undefined_object(byte_length.deref_object()) {
        view_byte_length = buffer_byte_length.wrapping_sub(view_byte_offset);
        length_tracking = *StrongAlias::<ResizableFlagTag, bool>::value_2(&mut JSArrayBuffer::is_resizable_by_js(
            array_buffer.arrow().arrow().arrow(),
        ));
    } else {
        // 11. Else,
        //       a. Set byteLengthChecked be ? ToIndex(byteLength).
        //       b. Let viewByteLength be byteLengthChecked.
        //       c. If offset + viewByteLength > bufferByteLength, throw a
        //          range_error exception.
        assign_return_failure_on_exception!(
            &raw mut byte_length,
            Object::to_index_direct_handle(isolate, byte_length, MessageTemplate::InvalidDataViewLength),
            isolate
        );
        if view_byte_offset as f64 + Object::number_value_object(byte_length.deref_object()) > buffer_byte_length as f64
        {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidDataViewLength,
                        byte_length,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        view_byte_length = rt::f64_to_usize(Object::number_value_object(byte_length.deref_object()));
    }
    let is_backed_by_rab = *StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(
        array_buffer.arrow().arrow().arrow(),
    )) && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        array_buffer.arrow().arrow().arrow(),
    ));
    // 12. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    //     "%DataViewPrototype%", «[[DataView]], [[ViewedArrayBuffer]],
    //     [[byte_length]], [[byte_offset]]»).
    let mut result = DirectHandle::<JSObject>::new();
    if is_backed_by_rab || length_tracking {
        // Create a JSRabGsabDataView.
        let mut initial_map = DirectHandle::<Map>::new();
        assign_return_failure_on_exception!(
            &raw mut initial_map,
            JSFunction::get_derived_rab_gsab_data_view_map(isolate, new_target),
            isolate
        );
        assign_return_failure_on_exception!(
            &raw mut result,
            JSObject::new_with_map(
                isolate,
                initial_map,
                DirectHandle::<AllocationSite>::new(),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper
            ),
            isolate
        );
    } else {
        // Create a JSDataView.
        assign_return_failure_on_exception_2!(
            &raw mut result,
            JSObject::make(
                target,
                new_target,
                DirectHandle::<AllocationSite>::new(),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper
            ),
            isolate
        );
    }
    let data_view = cast::<
        DirectHandle<JSObject>,
        DirectHandle<JSDataViewOrRabGsabDataView>,
        JSDataViewOrRabGsabDataView,
        JSObject,
    >(result);
    // Must fully initialize the JSDataViewOrRabGsabDataView here so that it
    // passes ObjectVerify, which may for example be triggered when allocating
    // error objects below.
    let raw = data_view.deref();
    for i in 0..ArrayBufferView::EMBEDDER_FIELD_COUNT {
        // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
        JSObject::set_embedder_field_smi(raw.arrow() as *mut JSObject, i, Smi::zero());
    }
    JSArrayBufferView::set_bit_field(raw.arrow() as *mut JSArrayBufferView, JSArrayBufferViewBits::new(0));
    JSArrayBufferView::set_is_backed_by_rab(raw.arrow() as *mut JSArrayBufferView, is_backed_by_rab);
    JSArrayBufferView::set_is_length_tracking(raw.arrow() as *mut JSArrayBufferView, length_tracking);
    JSArrayBufferView::set_byte_length(raw.arrow() as *mut JSArrayBufferView, 0);
    JSArrayBufferView::set_byte_offset(raw.arrow() as *mut JSArrayBufferView, 0);
    JSDataViewOrRabGsabDataView::set_data_pointer(
        raw.arrow(),
        isolate,
        JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
    );
    JSArrayBufferView::set_buffer(
        raw.arrow() as *mut JSArrayBufferView,
        array_buffer.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 13. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.arrow().arrow().arrow()) {
        throw_new_error_return_failure!(isolate, method_name);
    }
    // attach_view only after the detach check, so a detached buffer does not end
    // up tracking a view that is never returned to script (the orphan view's
    // was_detached() would still be true, but the buffer's views list would be
    // inconsistent with its detached state). The remaining steps below cannot
    // detach the buffer, so attaching here is safe.
    JSArrayBuffer::attach_view(
        array_buffer.arrow().arrow().arrow(),
        <Tagged<JSArrayBufferView>>::from_tagged::<JSDataViewOrRabGsabDataView>(data_view.deref()),
    );
    // 14. Let getBufferByteLength be
    //     MakeIdempotentArrayBufferByteLengthGetter(SeqCst).
    // 15. Set bufferByteLength be getBufferByteLength(buffer).
    buffer_byte_length = JSArrayBuffer::get_byte_length(array_buffer.arrow().arrow().arrow());
    // 16. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidOffset,
                    byte_offset,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 17. If byteLengthChecked is not empty, then
    //       a. If offset + viewByteLength > bufferByteLength, throw a RangeError
    //       exception.
    if !length_tracking && view_byte_offset.wrapping_add(view_byte_length) > buffer_byte_length {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidDataViewLength,
                    byte_length,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 18. Set O.[[ViewedArrayBuffer]] to buffer.
    // Already done during initialization of the JSDataView above.

    // 19. Set O.[[ByteLength]] to viewByteLength.
    JSArrayBufferView::set_byte_length(
        data_view.arrow().arrow().arrow() as *mut JSArrayBufferView,
        if length_tracking { 0 } else { view_byte_length },
    );
    // 20. Set O.[[ByteOffset]] to offset.
    JSArrayBufferView::set_byte_offset(data_view.arrow().arrow().arrow() as *mut JSArrayBufferView, view_byte_offset);
    JSDataViewOrRabGsabDataView::set_data_pointer(
        data_view.arrow().arrow().arrow(),
        isolate,
        (JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()) as *mut u8).add(view_byte_offset)
            as *mut rt::c_void,
    );
    // 21. Return O.
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

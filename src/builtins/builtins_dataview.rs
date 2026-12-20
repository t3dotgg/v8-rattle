// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-dataview.cc

use crate::include::v8_array_buffer::ArrayBufferView;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::{ResizableFlag, SharedFlag};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver,
    DirectHandle_Map, DirectHandle_Object, HandleScope,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSArrayBuffer_06f5, Cast_JSReceiver_HeapObject_Handle, Cast_df83};
use crate::src::objects::heap_object::IsJSArrayBuffer;
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferView_Bits, JSDataViewOrRabGsabDataView,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_JSArrayBufferView, Tagged_JSDataViewOrRabGsabDataView, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn DataViewConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DataViewConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DataViewConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DataView constructor".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"DataView".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let buffer = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut byte_offset = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut byte_length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 3));
    // 2. Perform ? RequireInternalSlot(buffer, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(buffer.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kDataViewNotArrayBuffer)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = Cast_JSArrayBuffer_06f5(buffer, SourceLocation::CurrentIfDebug());
    let isolate___3 = isolate;
    if !Object::ToIndex_Object_DirectHandle(isolate, byte_offset, message_template::kInvalidOffset)
        .To_Object(&raw mut byte_offset)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let view_byte_offset: usize = rt::f64_to_usize(Object::NumberValue_Tagged_Object(byte_offset.op_deref()));
    // 4. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow().op_arrow()) {
        let isolate___4 = isolate;
        return Isolate::Throw(
            isolate___4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___4),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Let bufferByteLength be ArrayBufferByteLength(buffer, SeqCst).
    let mut buffer_byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow().op_arrow());
    // 6. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        let isolate___5 = isolate;
        return Isolate::Throw(
            isolate___5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate___5),
                    message_template::kInvalidOffset,
                    byte_offset,
                )
                .op_deref()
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
    let mut view_byte_length: usize = 0;
    let mut length_tracking: bool = false;
    if IsUndefined(byte_length.op_deref()) {
        view_byte_length = buffer_byte_length.wrapping_sub(view_byte_offset);
        length_tracking = *ResizableFlag::base_value_85349(&mut JSArrayBuffer::is_resizable_by_js(
            array_buffer.op_arrow().op_arrow().op_arrow(),
        ));
    } else {
        let isolate___6 = isolate;
        if !Object::ToIndex_Object_DirectHandle(isolate, byte_length, message_template::kInvalidDataViewLength)
            .To_Object(&raw mut byte_length)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
            );
        }
        if view_byte_offset as f64 + Object::NumberValue_Tagged_Object(byte_length.op_deref())
            > buffer_byte_length as f64
        {
            let isolate___7 = isolate;
            return Isolate::Throw(
                isolate___7,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate___7),
                        message_template::kInvalidDataViewLength,
                        byte_length,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        view_byte_length = rt::f64_to_usize(Object::NumberValue_Tagged_Object(byte_length.op_deref()));
    }
    let is_backed_by_rab: bool =
        *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(array_buffer.op_arrow().op_arrow().op_arrow()))
            && !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow().op_arrow()));
    // 12. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    //     "%DataViewPrototype%", «[[DataView]], [[ViewedArrayBuffer]],
    //     [[ByteLength]], [[ByteOffset]]»).
    let mut result = DirectHandle_JSObject::new();
    if is_backed_by_rab || length_tracking {
        // Create a JSRabGsabDataView.
        let mut initial_map = DirectHandle_Map::new();
        let isolate___8 = isolate;
        if !JSFunction::GetDerivedRabGsabDataViewMap(isolate, new_target).To_Map(&raw mut initial_map) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
            );
        }
        let isolate___9 = isolate;
        if !JSObject::NewWithMap(
            isolate,
            initial_map,
            DirectHandle_AllocationSite::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        )
        .To_JSObject(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___9).exception().base.base.base,
            );
        }
    } else {
        let isolate___10 = isolate;
        if !JSObject::New(
            target,
            new_target,
            DirectHandle_AllocationSite::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        )
        .To_JSObject_DirectHandle_JSObject_ptr(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___10).exception().base.base.base,
            );
        }
    }
    let data_view = Cast_df83(result, SourceLocation::CurrentIfDebug());
    // Must fully initialize the JSDataViewOrRabGsabDataView here so that it
    // passes ObjectVerify, which may for example be triggered when allocating
    // error objects below.
    let raw: Tagged_JSDataViewOrRabGsabDataView = data_view.op_deref();
    for i in 0..ArrayBufferView::kEmbedderFieldCount {
        // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
        JSObject::SetEmbedderField(&raw mut (*raw.op_arrow()).base.base.base, i, Smi::zero());
    }
    JSArrayBufferView::set_bit_field(raw.op_arrow() as *mut JSArrayBufferView, JSArrayBufferView_Bits::new(0));
    JSArrayBufferView::set_is_backed_by_rab(raw.op_arrow() as *mut JSArrayBufferView, is_backed_by_rab);
    JSArrayBufferView::set_is_length_tracking(raw.op_arrow() as *mut JSArrayBufferView, length_tracking);
    JSArrayBufferView::set_byte_length(raw.op_arrow() as *mut JSArrayBufferView, 0);
    JSArrayBufferView::set_byte_offset(raw.op_arrow() as *mut JSArrayBufferView, 0);
    JSDataViewOrRabGsabDataView::set_data_pointer(
        raw.op_arrow(),
        isolate,
        JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow().op_arrow()),
    );
    JSArrayBufferView::set_buffer(
        raw.op_arrow() as *mut JSArrayBufferView,
        array_buffer.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    // 13. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow().op_arrow()) {
        let isolate___11 = isolate;
        return Isolate::Throw(
            isolate___11,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___11),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // AttachView only after the detach check, so a detached buffer does not end
    // up tracking a view that is never returned to script (the orphan view's
    // WasDetached() would still be true, but the buffer's views list would be
    // inconsistent with its detached state). The remaining steps below cannot
    // detach the buffer, so attaching here is safe.
    JSArrayBuffer::AttachView(
        array_buffer.op_arrow().op_arrow().op_arrow(),
        Tagged_JSArrayBufferView::new_JSDataViewOrRabGsabDataView(data_view.op_deref()),
    );
    // 14. Let getBufferByteLength be
    //     MakeIdempotentArrayBufferByteLengthGetter(SeqCst).
    // 15. Set bufferByteLength be getBufferByteLength(buffer).
    buffer_byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow().op_arrow());
    // 16. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        let isolate___12 = isolate;
        return Isolate::Throw(
            isolate___12,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate___12),
                    message_template::kInvalidOffset,
                    byte_offset,
                )
                .op_deref()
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
        let isolate___13 = isolate;
        return Isolate::Throw(
            isolate___13,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate___13),
                    message_template::kInvalidDataViewLength,
                    byte_length,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 19. Set O.[[ByteLength]] to viewByteLength.
    JSArrayBufferView::set_byte_length(
        data_view.op_arrow().op_arrow().op_arrow() as *mut JSArrayBufferView,
        if length_tracking { 0 } else { view_byte_length },
    );
    // 20. Set O.[[ByteOffset]] to offset.
    JSArrayBufferView::set_byte_offset(
        data_view.op_arrow().op_arrow().op_arrow() as *mut JSArrayBufferView,
        view_byte_offset,
    );
    JSDataViewOrRabGsabDataView::set_data_pointer(
        data_view.op_arrow().op_arrow().op_arrow(),
        isolate,
        (JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow().op_arrow()) as *mut u8).add(view_byte_offset)
            as *mut rt::c_void,
    );
    // 21. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

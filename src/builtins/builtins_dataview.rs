// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-dataview.cc

use crate::include::v8_array_buffer::ArrayBufferView;
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{ResizableFlagTag, SharedFlagTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::heap_object::{HeapObject, IsJSArrayBuffer};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferView_Bits, JSDataViewOrRabGsabDataView,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    // -----------------------------------------------------------------------------
    // https://tc39.es/ecma262/#sec-dataview-objects

    /// https://tc39.es/ecma262/#sec-dataview-constructor
    pub unsafe fn DataViewConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // https://tc39.es/ecma262/#sec-dataview-objects

        // https://tc39.es/ecma262/#sec-dataview-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DataViewConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DataViewConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DataView constructor".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"DataView".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let buffer = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut byte_offset = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut byte_length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
    // 2. Perform ? RequireInternalSlot(buffer, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(buffer.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_3), message_template::kDataViewNotArrayBuffer)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSArrayBuffer>(buffer, SourceLocation::CurrentIfDebug());
    // 3. Let offset be ? ToIndex(byteOffset).
    let isolate_4 = isolate;
    if !Object::ToIndex_Object_DirectHandle(isolate, byte_offset, message_template::kInvalidOffset)
        .internal_To_T_const_289_0bbc7(&raw mut byte_offset)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let view_byte_offset: usize =
        rt::f64_to_usize(Object::NumberValue_Tagged_Object(byte_offset.internal_op_deref_const_1a7e3()));
    // 4. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_5),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Let bufferByteLength be ArrayBufferByteLength(buffer, SeqCst).
    let mut buffer_byte_length =
        JSArrayBuffer::GetByteLength(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // 6. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate_6),
                    message_template::kInvalidOffset,
                    byte_offset,
                )
                .internal_op_deref_const_a21ff()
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
    if IsUndefined(byte_length.internal_op_deref_const_1a7e3()) {
        view_byte_length = buffer_byte_length.wrapping_sub(view_byte_offset);
        length_tracking = *StrongAlias::<ResizableFlagTag, bool>::base_value_c69e5(
            &mut JSArrayBuffer::is_resizable_by_js(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
    } else {
        // 11. Else,
        //       a. Set byteLengthChecked be ? ToIndex(byteLength).
        //       b. Let viewByteLength be byteLengthChecked.
        //       c. If offset + viewByteLength > bufferByteLength, throw a
        //          RangeError exception.
        let isolate_7 = isolate;
        if !Object::ToIndex_Object_DirectHandle(isolate, byte_length, message_template::kInvalidDataViewLength)
            .internal_To_T_const_289_0bbc7(&raw mut byte_length)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
            );
        }
        if view_byte_offset as f64 + Object::NumberValue_Tagged_Object(byte_length.internal_op_deref_const_1a7e3())
            > buffer_byte_length as f64
        {
            let isolate_8 = isolate;
            return Isolate::Throw(
                isolate_8,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate_8),
                        message_template::kInvalidDataViewLength,
                        byte_length,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        view_byte_length =
            rt::f64_to_usize(Object::NumberValue_Tagged_Object(byte_length.internal_op_deref_const_1a7e3()));
    }
    let is_backed_by_rab = *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ));
    // 12. Let O be ? OrdinaryCreateFromConstructor(NewTarget,
    //     "%DataViewPrototype%", «[[DataView]], [[ViewedArrayBuffer]],
    //     [[ByteLength]], [[ByteOffset]]»).
    let mut result = DirectHandle::<JSObject>::new();
    if is_backed_by_rab || length_tracking {
        // Create a JSRabGsabDataView.
        let mut initial_map = DirectHandle::<Map>::new();
        let isolate_9 = isolate;
        if !JSFunction::GetDerivedRabGsabDataViewMap(isolate, new_target)
            .internal_To_T_const_289_0bbc7(&raw mut initial_map)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
            );
        }
        let isolate_10 = isolate;
        if !JSObject::NewWithMap(
            isolate,
            initial_map,
            DirectHandle::<AllocationSite>::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
            );
        }
    } else {
        // Create a JSDataView.
        let isolate_11 = isolate;
        if !JSObject::New(
            target,
            new_target,
            DirectHandle::<AllocationSite>::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_11).exception().base.base.base,
            );
        }
    }
    let data_view = internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSDataViewOrRabGsabDataView>(
        result,
        SourceLocation::CurrentIfDebug(),
    );
    // Must fully initialize the JSDataViewOrRabGsabDataView here so that it
    // passes ObjectVerify, which may for example be triggered when allocating
    // error objects below.
    let raw = data_view.internal_op_deref_const_6bcd5();
    for i in 0..ArrayBufferView::kEmbedderFieldCount {
        // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
        JSObject::SetEmbedderField(raw.op_arrow() as *mut JSObject, i, Smi::zero());
    }
    JSArrayBufferView::set_bit_field(raw.op_arrow() as *mut JSArrayBufferView, JSArrayBufferView_Bits::new(0));
    JSArrayBufferView::set_is_backed_by_rab(raw.op_arrow() as *mut JSArrayBufferView, is_backed_by_rab);
    JSArrayBufferView::set_is_length_tracking(raw.op_arrow() as *mut JSArrayBufferView, length_tracking);
    JSArrayBufferView::set_byte_length(raw.op_arrow() as *mut JSArrayBufferView, 0);
    JSArrayBufferView::set_byte_offset(raw.op_arrow() as *mut JSArrayBufferView, 0);
    JSDataViewOrRabGsabDataView::set_data_pointer(
        raw.op_arrow(),
        isolate,
        JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    JSArrayBufferView::set_buffer(
        raw.op_arrow() as *mut JSArrayBufferView,
        array_buffer.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    // 13. If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_12 = isolate;
        return Isolate::Throw(
            isolate_12,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_12),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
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
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        internal_Tagged_c3d49::<JSArrayBufferView, Tagged_HeapObject>::internal_new_T_768_2b277::<
            JSDataViewOrRabGsabDataView,
        >(data_view.internal_op_deref_const_6bcd5()),
    );
    // 14. Let getBufferByteLength be
    //     MakeIdempotentArrayBufferByteLengthGetter(SeqCst).
    // 15. Set bufferByteLength be getBufferByteLength(buffer).
    buffer_byte_length =
        JSArrayBuffer::GetByteLength(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // 16. If offset > bufferByteLength, throw a RangeError exception.
    if view_byte_offset > buffer_byte_length {
        let isolate_13 = isolate;
        return Isolate::Throw(
            isolate_13,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate_13),
                    message_template::kInvalidOffset,
                    byte_offset,
                )
                .internal_op_deref_const_a21ff()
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
        let isolate_14 = isolate;
        return Isolate::Throw(
            isolate_14,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate_14),
                    message_template::kInvalidDataViewLength,
                    byte_length,
                )
                .internal_op_deref_const_a21ff()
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
        data_view.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSArrayBufferView,
        if length_tracking { 0 } else { view_byte_length },
    );
    // 20. Set O.[[ByteOffset]] to offset.
    JSArrayBufferView::set_byte_offset(
        data_view.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSArrayBufferView,
        view_byte_offset,
    );
    JSDataViewOrRabGsabDataView::set_data_pointer(
        data_view.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        (JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8)
            .add(view_byte_offset) as *mut rt::c_void,
    );
    // 21. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

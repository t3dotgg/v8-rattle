// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/value-serializer.cc, src/objects/value-serializer.h
// What libv8.so has in another form than src/objects/value_serializer.rs, or alone.

use super::*;
use crate::include::v8_value_serializer::{ValueDeserializerDelegateVtable, ValueSerializerDelegateVtable};

impl ValueSerializer {
    pub unsafe fn construct_with_delegate(
        this: *mut Self,
        isolate: *mut Isolate,
        delegate: *mut ValueSerializerDelegate,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        (*this).isolate = isolate;
        (*this).delegate = delegate;
        (*this).buffer = std::ptr::null_mut::<u8>();
        (*this).buffer_size = 0;
        (*this).buffer_capacity = 0;
        (*this).has_custom_host_objects = false;
        (*this).treat_array_buffer_views_as_host_objects = false;
        (*this).out_of_memory = false;
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"ValueSerializer".as_ptr());
        (*this).id_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            Isolate::heap_mut(isolate),
            ZoneAllocationPolicy::with_zone(&raw mut (*this).zone),
        );
        (*this).next_id = 0;
        (*this).array_buffer_transfer_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            Isolate::heap_mut(isolate),
            ZoneAllocationPolicy::with_zone(&raw mut (*this).zone),
        );
        (*this).shared_object_conveyor = std::ptr::null_mut::<SharedObjectConveyorHandles>();
        (*this).share_immutable_array_buffer = share_immutable_array_buffer;
        (*this).shared_immutable_backing_stores = VectorBackingStore_2::new();
        if !(*this).delegate.is_null() {
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            (*this).has_custom_host_objects = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
                .has_custom_host_object)((*this).delegate, v8_isolate);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).buffer.is_null() {
            if !(*this).delegate.is_null() {
                ((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).free_buffer_memory)(
                    (*this).delegate,
                    (*this).buffer as *mut rt::c_void,
                );
            } else {
                free((*this).buffer as *mut rt::c_void);
            }
        }
        VectorBackingStore_2::destroy_2(&raw mut (*this).shared_immutable_backing_stores);
        IdentityMapZoneAllocationPolicy::<u32>::destroy(&raw mut (*this).array_buffer_transfer_map);
        IdentityMapZoneAllocationPolicy::<u32>::destroy(&raw mut (*this).id_map);
        Zone::destroy(&raw mut (*this).zone);
    }

    /// Managing allocations of the internal buffer.
    pub unsafe fn expand_buffer(this: *mut Self, required_capacity: usize) -> Maybe<bool> {
        let requested_capacity = required_capacity.max((*this).buffer_capacity.wrapping_mul(2)).wrapping_add(64);
        let mut provided_capacity: usize = 0;
        let new_buffer: *mut rt::c_void;
        if !(*this).delegate.is_null() {
            new_buffer = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
                .reallocate_buffer_memory)(
                (*this).delegate,
                (*this).buffer as *mut rt::c_void,
                requested_capacity,
                &raw mut provided_capacity,
            );
        } else {
            new_buffer = realloc((*this).buffer as *mut rt::c_void, requested_capacity);
            provided_capacity = requested_capacity;
        }
        if !new_buffer.is_null() {
            (*this).buffer = new_buffer as *mut u8;
            (*this).buffer_capacity = provided_capacity;
            just::<bool>(true)
        } else {
            (*this).out_of_memory = true;
            nothing_bool()
        }
    }

    pub unsafe fn write_js_array_buffer(this: *mut Self, array_buffer: DirectHandle<JSArrayBuffer>) -> Maybe<bool> {
        if *SharedFlag::to_bool(&JSArrayBuffer::is_shared(array_buffer.arrow().arrow().arrow())) {
            if (*this).delegate.is_null() {
                return Self::throw_data_clone_error_with_arg0(
                    this,
                    MessageTemplate::DataCloneError,
                    DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
                );
            }
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            let index: Maybe<u32> = rt::same_bytes(((**((*this).delegate
                as *const *const ValueSerializerDelegateVtable))
                .get_shared_array_buffer_id)(
                (*this).delegate,
                v8_isolate,
                rt::same_bytes(Utils::to_local_shared(array_buffer)),
            ));
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return nothing_bool();
            }
            Self::write_tag(this, serialization_tag::SHARED_ARRAY_BUFFER);
            Self::write_varint_u32(this, Maybe::<u32>::from_just(&raw const index));
            // SharedArrayBuffers that are actually WebAssembly memories need special
            // handling because they have metadata that may diverge from their
            // BackingStore's.
            //
            // These are handled by also serializing/deserializing their corresponding
            // WebAssembly.Memory object.
            //
            // See comment for WasmMemoryObject::fix_up_resizable_array_buffer for details.
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
            );
            if backing_store.to_bool() && BackingStore::is_wasm_memory(backing_store.arrow()) {
                if *ResizableFlag::to_bool(&JSArrayBuffer::is_resizable_by_js(array_buffer.arrow().arrow().arrow())) {
                    let memory = Object::get_property_isolate(
                        (*this).isolate,
                        DirectHandle::<JSAny>::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::<Name>::from_handle_symbol(
                            FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(Isolate::factory(
                                (*this).isolate,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                    )
                    .to_handle_checked();
                    check!(is_wasm_memory_object(memory.deref_object()), c"IsWasmMemoryObject(*memory)");
                    Self::write_varint_u8(this, wasm_memory_array_buffer_tag::RESIZABLE);
                    if !Self::write_js_receiver(
                        this,
                        DirectHandle::<JSReceiver>::from_handle(cast::<
                            Handle<Object>,
                            Handle<JSReceiver>,
                            JSReceiver,
                            Object,
                        >(memory)),
                    )
                    .from_maybe(&false)
                    {
                        return nothing_bool();
                    }
                } else {
                    Self::write_varint_u8(this, wasm_memory_array_buffer_tag::FIXED_LENGTH);
                    Self::write_varint_usize(this, JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow()));
                }
            }
            return Self::throw_if_out_of_memory(this);
        }
        let transfer_entry = IdentityMapZoneAllocationPolicy::<u32>::find(
            &raw const (*this).array_buffer_transfer_map,
            DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
        );
        if !transfer_entry.is_null() {
            Self::write_tag(this, serialization_tag::ARRAY_BUFFER_TRANSFER);
            Self::write_varint_u32(this, *transfer_entry);
            return Self::throw_if_out_of_memory(this);
        }
        if JSArrayBuffer::was_detached(array_buffer.arrow().arrow().arrow()) {
            return Self::throw_data_clone_error(this, MessageTemplate::DataCloneErrorDetachedArrayBuffer);
        }
        let byte_length = JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow());
        if byte_length > u32::MAX as usize {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
            );
        }
        let is_resizable = JSArrayBuffer::is_resizable_by_js(array_buffer.arrow().arrow().arrow());
        if *ResizableFlag::to_bool(&raw const is_resizable) {
            Self::write_tag(this, serialization_tag::RESIZABLE_ARRAY_BUFFER);
            Self::write_varint_usize(this, byte_length);
            Self::write_varint_usize(this, JSArrayBuffer::max_byte_length(array_buffer.arrow().arrow().arrow()));
            Self::write_raw_bytes(
                this,
                JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
                byte_length,
            );
            return Self::throw_if_out_of_memory(this);
        }
        if JSArrayBuffer::is_immutable(array_buffer.arrow().arrow().arrow()) {
            if matches!((*this).share_immutable_array_buffer, SharedImmutableArrayBufferMode::Enabled)
                && V8_FLAGS.js_postmessage_share_immutable_arraybuffer.to_bool()
            {
                rt::scoped!(
                    shared_ptr<BackingStore>,
                    backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
                );
                if backing_store.to_bool() {
                    let it = find_wrap_iter_3::<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>>(
                        VectorBackingStore_2::begin_mut(&raw mut (*this).shared_immutable_backing_stores),
                        VectorBackingStore_2::end_mut(&raw mut (*this).shared_immutable_backing_stores),
                        &raw const backing_store,
                    );
                    let id: u32;
                    if !eq_wrap_iter::<shared_ptr<BackingStore>>(
                        it,
                        VectorBackingStore_2::end_mut(&raw mut (*this).shared_immutable_backing_stores),
                    ) {
                        id = sub_wrap_iter_ptr_ptr::<shared_ptr<BackingStore>>(
                            it,
                            VectorBackingStore_2::begin_mut(&raw mut (*this).shared_immutable_backing_stores),
                        ) as u32;
                    } else {
                        id = VectorBackingStore_2::size(&raw const (*this).shared_immutable_backing_stores) as u32;
                        VectorBackingStore_2::push_back_copy_8(
                            &raw mut (*this).shared_immutable_backing_stores,
                            &raw const backing_store,
                        );
                    }
                    Self::write_tag(this, serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER);
                    Self::write_varint_u32(this, id);
                    return Self::throw_if_out_of_memory(this);
                }
            }
            Self::write_tag(this, serialization_tag::IMMUTABLE_ARRAY_BUFFER);
        } else {
            Self::write_tag(this, serialization_tag::ARRAY_BUFFER);
        }
        Self::write_varint_usize(this, byte_length);
        Self::write_raw_bytes(this, JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()), byte_length);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_wasm_module(this: *mut Self, object: DirectHandle<WasmModuleObject>) -> Maybe<bool> {
        if (*this).delegate.is_null() {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_wasm_module_object(object),
            );
        }
        let transfer_id: Maybe<u32> = rt::same_bytes(((**((*this).delegate
            as *const *const ValueSerializerDelegateVtable))
            .get_wasm_module_transfer_id)(
            (*this).delegate,
            (*this).isolate as *mut v8_isolate::Isolate,
            rt::same_bytes(Utils::to_local_wasm_module_object(object)),
        ));
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        let mut id: u32 = 0;
        if Maybe::<u32>::to(&raw const transfer_id, &raw mut id) {
            Self::write_tag(this, serialization_tag::WASM_MODULE_TRANSFER);
            Self::write_varint_u32(this, id);
            return just::<bool>(true);
        }
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_shared_object(this: *mut Self, object: DirectHandle<HeapObject>) -> Maybe<bool> {
        if (*this).delegate.is_null() || !Isolate::has_shared_space((*this).isolate) {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_heap_object(object),
            );
        }
        // The first time a shared object is serialized, a new conveyor is made. This
        // conveyor is used for every shared object in this serialization and
        // subsequent deserialization sessions. The embedder owns the lifetime of the
        // conveyor.
        if (*this).shared_object_conveyor.is_null() {
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            rt::object!(v8_conveyor = SharedValueConveyor::construct(v8_isolate));
            (*this).shared_object_conveyor = (*v8_conveyor).private.get();
            if !((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).adopt_shared_value_conveyor)(
                (*this).delegate,
                v8_isolate,
                v8_conveyor,
            ) {
                (*this).shared_object_conveyor = std::ptr::null_mut::<SharedObjectConveyorHandles>();
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return nothing_bool();
                }
                return nothing_bool();
            }
        }
        Self::write_tag(this, serialization_tag::SHARED_OBJECT);
        Self::write_varint_u32(
            this,
            SharedObjectConveyorHandles::persist((*this).shared_object_conveyor, object.deref_heap_object()),
        );
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_host_object(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        Self::write_tag(this, serialization_tag::HOST_OBJECT);
        if (*this).delegate.is_null() {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function::<DirectHandle<JSObject>, JSObject>(
                        Isolate::factory((*this).isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::error_function((*this).isolate)),
                        MessageTemplate::DataCloneError,
                        object,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_bool();
        }
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        rt::same_bytes::<_, Maybe<bool>>(((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
            .write_host_object)(
            (*this).delegate,
            v8_isolate,
            rt::same_bytes(Utils::to_local_js_object(object)),
        ));
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn is_host_object(this: *mut Self, js_object: DirectHandle<JSObject>) -> Maybe<bool> {
        if !(*this).has_custom_host_objects {
            return just::<bool>(
                JSObject::get_embedder_field_count_with_map(HeapObject::map(
                    js_object.arrow().arrow().arrow() as *const HeapObject
                )) != 0,
            );
        }
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let result: Maybe<bool> =
            rt::same_bytes(((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).is_host_object)(
                (*this).delegate,
                v8_isolate,
                rt::same_bytes(Utils::to_local_js_object(js_object)),
            ));
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        if (*this).out_of_memory {
            return Self::throw_if_out_of_memory(this);
        }
        result
    }

    #[inline(never)]
    pub unsafe fn throw_data_clone_error_with_arg0(
        this: *mut Self,
        index: MessageTemplate,
        arg0: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let message: DirectHandle<String> = {
            let mut t = rt::room!([DirectHandle<Object>; 1]);
            MessageFormatter::format(
                (*this).isolate,
                index,
                if arg0.is_null() {
                    ConstVector::<DirectHandle<Object>>::new()
                } else {
                    t = [arg0];
                    vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::of(
                        &raw const t,
                    ))
                },
            )
        };
        if !(*this).delegate.is_null() {
            ((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).throw_data_clone_error)(
                (*this).delegate,
                rt::same_bytes(Utils::to_local_string(message)),
            );
        } else {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function_string_2(
                        Isolate::factory((*this).isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::error_function((*this).isolate)),
                        message,
                        DirectHandle::<Object>::new(),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        nothing_bool()
    }
}

impl ValueDeserializer {
    pub unsafe fn read_js_array_buffer(
        this: *mut Self,
        is_shared: SharedFlag,
        is_resizable: ResizableFlag,
        is_immutable: bool,
    ) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        if *SharedFlag::to_bool(&raw const is_shared) {
            let mut clone_id: u32 = 0;
            let mut sab_value = Local::<SharedArrayBuffer>::new();
            if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut clone_id)
                || (*this).delegate.is_null()
                || !MaybeLocal::<SharedArrayBuffer>::to_local(
                    &rt::same_bytes::<_, MaybeLocal<SharedArrayBuffer>>(((**((*this).delegate
                        as *const *const ValueDeserializerDelegateVtable))
                        .get_shared_array_buffer_from_id)(
                        (*this).delegate,
                        (*this).isolate as *mut v8_isolate::Isolate,
                        clone_id,
                    )),
                    &raw mut sab_value,
                )
            {
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            let mut array_buffer =
                Utils::open_direct_handle_shared_array_buffer(Local::<SharedArrayBuffer>::deref(&raw const sab_value));
            Self::add_object_with_id(
                this,
                id,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
            );
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
            );
            if backing_store.to_bool() && BackingStore::is_wasm_memory(backing_store.arrow()) {
                JSReceiver::set_integrity_level(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
                    FROZEN,
                    ShouldThrow::DontThrow,
                )
                .check();
                let mut resizable_subtag: u8 = 0;
                if !Maybe::<u8>::to(&Self::read_varint_u8(this), &raw mut resizable_subtag) {
                    return MaybeDirectHandle::new();
                }
                if resizable_subtag == wasm_memory_array_buffer_tag::RESIZABLE {
                    JSArrayBuffer::set_is_resizable_by_js(
                        array_buffer.arrow().arrow().arrow(),
                        ResizableFlag::new(true),
                    );
                    // GSABs don't use byte_length getter; avoid DCHECK from firing.
                    JSArrayBuffer::set_byte_length(array_buffer.arrow().arrow().arrow(), 0);
                    let mut wasm_memory_obj = DirectHandle::<Object>::new();
                    if !Self::read_object(this).to_handle(&raw mut wasm_memory_obj) {
                        return MaybeDirectHandle::new();
                    }
                    if !is_wasm_memory_object(wasm_memory_obj.deref_object()) {
                        return MaybeDirectHandle::new();
                    }
                    // If this ArrayBuffer is the WasmMemoryObject's primary buffer,
                    // WasmMemoryObject::set_new_buffer will also fix it up and set the link.
                    // If it is not the primary buffer (e.g. displaced by
                    // toFixedLengthBuffer()), we must fix up max_byte_length and establish
                    // the link to the WasmMemoryObject here.
                    WasmMemoryObject::fix_up_resizable_array_buffer(
                        cast::<TaggedObject, Tagged<WasmMemoryObject>, WasmMemoryObject, Object>(
                            wasm_memory_obj.deref_object(),
                        )
                        .arrow(),
                        array_buffer.deref(),
                    );
                    Object::set_property_isolate(
                        (*this).isolate,
                        DirectHandle::<JSAny>::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::<Name>::from_handle_symbol(
                            FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(Isolate::factory(
                                (*this).isolate,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                        wasm_memory_obj,
                        StoreOrigin::MaybeKeyed,
                        nothing_should_throw(),
                    )
                    .check();
                } else if resizable_subtag == wasm_memory_array_buffer_tag::FIXED_LENGTH {
                    let mut byte_length: usize = 0;
                    if !Maybe::<usize>::to(&Self::read_varint_usize(this), &raw mut byte_length) {
                        return MaybeDirectHandle::new();
                    }
                    if byte_length > JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow()) {
                        return MaybeDirectHandle::new();
                    }
                    JSArrayBuffer::set_byte_length(array_buffer.arrow().arrow().arrow(), byte_length);
                    JSArrayBuffer::set_max_byte_length(array_buffer.arrow().arrow().arrow(), byte_length);
                } else {
                    return MaybeDirectHandle::new();
                }
            }
            return MaybeDirectHandle::from_direct_handle(array_buffer);
        }
        let mut byte_length: usize = 0;
        if !Self::read_size_t(this, &raw mut byte_length) {
            return MaybeDirectHandle::new();
        }
        let mut max_byte_length = byte_length;
        if *ResizableFlag::to_bool(&raw const is_resizable) {
            if !Self::read_size_t(this, &raw mut max_byte_length) {
                return MaybeDirectHandle::new();
            }
            if byte_length > max_byte_length {
                return MaybeDirectHandle::new();
            }
        }
        if byte_length > rt::ptr_diff((*this).end, (*this).position) as usize {
            return MaybeDirectHandle::new();
        }
        let result = MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(
            Factory::new_js_array_buffer_and_backing_store_usize(
                Isolate::factory((*this).isolate),
                byte_length,
                max_byte_length,
                InitializedFlag::new(false),
                if *ResizableFlag::to_bool(&raw const is_resizable) {
                    ResizableFlag::new(true)
                } else {
                    ResizableFlag::new(false)
                },
                AllocationType::Young,
            ),
        );
        let mut array_buffer = DirectHandle::<JSArrayBuffer>::new();
        if !result.to_handle(&raw mut array_buffer) {
            return result;
        }
        if is_immutable {
            JSArrayBuffer::make_immutable(array_buffer.arrow().arrow().arrow(), (*this).isolate);
        }
        if byte_length > 0 {
            rt::memcpy(
                JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
                (*this).position as *const rt::c_void,
                byte_length,
            );
        }
        (*this).position = (*this).position.add(byte_length);
        Self::add_object_with_id(
            this,
            id,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
        );
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }
}

impl ValueDeserializer {
    pub unsafe fn read_wasm_module_transfer(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        let mut transfer_id: u32 = 0;
        let mut module_value = Local::<Value>::new();
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut transfer_id)
            || (*this).delegate.is_null()
            || !MaybeLocal::<v8_wasm::WasmModuleObject>::to_local_2::<Value>(
                &rt::same_bytes::<_, MaybeLocal<v8_wasm::WasmModuleObject>>(((**((*this).delegate
                    as *const *const ValueDeserializerDelegateVtable))
                    .get_wasm_module_from_id)(
                    (*this).delegate,
                    (*this).isolate as *mut v8_isolate::Isolate,
                    transfer_id,
                )),
                &raw mut module_value,
            )
        {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let module = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const module_value) as *const Data),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(module));
        MaybeDirectHandle::from_direct_handle(module)
    }
}

impl ValueDeserializer {
    pub unsafe fn read_shared_object(this: *mut Self) -> MaybeDirectHandle<HeapObject> {
        stack_check!((*this).isolate, MaybeDirectHandle::<HeapObject>::new());
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut shared_object_id: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut shared_object_id) {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        if (*this).delegate.is_null() {
            throw_deserialization_exception_if_none_pending((*this).isolate);
            return MaybeDirectHandle::new();
        }
        if (*this).shared_object_conveyor.is_null() {
            let conveyor: *const SharedValueConveyor = ((**((*this).delegate
                as *const *const ValueDeserializerDelegateVtable))
                .get_shared_value_conveyor)(
                (*this).delegate, (*this).isolate as *mut v8_isolate::Isolate
            );
            if conveyor.is_null() {
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            (*this).shared_object_conveyor = (*conveyor).private.get();
        }
        let shared_object = DirectHandle::<HeapObject>::with_object_heap_object(
            SharedObjectConveyorHandles::get_persisted((*this).shared_object_conveyor, shared_object_id),
            (*this).isolate,
        );
        Self::add_object_with_id(
            this,
            id,
            cast::<DirectHandle<HeapObject>, DirectHandle<JSReceiver>, JSReceiver, HeapObject>(shared_object),
        );
        MaybeDirectHandle::from_direct_handle(shared_object)
    }

    pub unsafe fn read_host_object(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        if (*this).delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        stack_check!((*this).isolate, MaybeDirectHandle::<JSObject>::new());
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let mut object = Local::<v8_object::Object>::new();
        if !MaybeLocal::<v8_object::Object>::to_local(
            &rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(((**((*this).delegate
                as *const *const ValueDeserializerDelegateVtable))
                .read_host_object)(
                (*this).delegate, v8_isolate
            )),
            &raw mut object,
        ) {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let js_object = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&raw const object)),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(js_object));
        MaybeDirectHandle::from_direct_handle(js_object)
    }
}

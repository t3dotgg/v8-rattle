// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/value-serializer.cc, src/objects/value-serializer.h
// What libv8.so has in another form than src/objects/value_serializer.rs, or alone.

use super::*;
use crate::include::v8_wasm;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value_serializer::{ValueDeserializerDelegateVtable, ValueSerializerDelegateVtable};

impl ValueSerializer {
    pub unsafe fn construct_with_delegate(
        &self,
        isolate: Ptr<Isolate>,
        delegate: Ptr<ValueSerializerDelegate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        self.m().isolate = isolate;
        self.m().delegate = delegate;
        self.m().buffer = Ptr::null();
        self.m().buffer_size = 0;
        self.m().buffer_capacity = 0;
        self.m().has_custom_host_objects = false;
        self.m().treat_array_buffer_views_as_host_objects = false;
        self.m().out_of_memory = false;
        self.zone.construct(isolate.allocator(), c"ValueSerializer".p());
        self.m().id_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            isolate.heap_mut(),
            ZoneAllocationPolicy::with_zone(self.zone.p()),
        );
        self.m().next_id = 0;
        self.m().array_buffer_transfer_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            isolate.heap_mut(),
            ZoneAllocationPolicy::with_zone(self.zone.p()),
        );
        self.m().shared_object_conveyor = Ptr::null();
        self.m().share_immutable_array_buffer = share_immutable_array_buffer;
        self.m().shared_immutable_backing_stores = VectorBackingStore_2::new();
        if !self.delegate.is_null() {
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            self.m().has_custom_host_objects = ((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
                .has_custom_host_object)(
                self.delegate.raw(), v8_isolate.raw()
            );
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.buffer.is_null() {
            if !self.delegate.is_null() {
                ((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>()).free_buffer_memory)(
                    self.delegate.raw(),
                    self.buffer.raw() as *mut rt::c_void,
                );
            } else {
                free(self.buffer.cast());
            }
        }
        self.shared_immutable_backing_stores.destroy_2();
        self.array_buffer_transfer_map.destroy();
        self.id_map.destroy();
        self.zone.destroy();
    }

    /// Managing allocations of the internal buffer.
    pub unsafe fn expand_buffer(&self, required_capacity: usize) -> Maybe<bool> {
        let requested_capacity = required_capacity.max(self.buffer_capacity.wrapping_mul(2)).wrapping_add(64);
        let mut provided_capacity: usize = 0;
        let new_buffer: Ptr<rt::c_void>;
        if !self.delegate.is_null() {
            new_buffer = Ptr::new(((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
                .reallocate_buffer_memory)(
                self.delegate.raw(),
                self.buffer.raw() as *mut rt::c_void,
                requested_capacity,
                provided_capacity.p().raw(),
            ));
        } else {
            new_buffer = realloc(self.buffer.cast(), requested_capacity);
            provided_capacity = requested_capacity;
        }
        if !new_buffer.is_null() {
            self.m().buffer = new_buffer.cast();
            self.m().buffer_capacity = provided_capacity;
            just(true)
        } else {
            self.m().out_of_memory = true;
            nothing::<bool>()
        }
    }

    pub unsafe fn write_js_array_buffer(&self, array_buffer: DirectHandle<JSArrayBuffer>) -> Maybe<bool> {
        if *array_buffer.is_shared().to_ref() {
            if self.delegate.is_null() {
                return self.throw_data_clone_error_with_arg0(
                    MessageTemplate::DataCloneError,
                    DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                );
            }
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            let index: Maybe<u32> = rt::same_bytes(((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
                .get_shared_array_buffer_id)(
                self.delegate.raw(),
                v8_isolate.raw(),
                rt::same_bytes(Utils::to_local_shared(array_buffer)),
            ));
            let isolate = self.isolate;
            if isolate.has_exception() {
                return nothing::<bool>();
            }
            self.write_tag(serialization_tag::SHARED_ARRAY_BUFFER);
            self.write_varint_u32(index.from_just());
            // SharedArrayBuffers that are actually WebAssembly memories need special
            // handling because they have metadata that may diverge from their
            // BackingStore's.
            //
            // These are handled by also serializing/deserializing their corresponding
            // WebAssembly.Memory object.
            //
            // See comment for WasmMemoryObject::fix_up_resizable_array_buffer for details.
            rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
            if backing_store.to_bool() && backing_store.is_wasm_memory() {
                if *array_buffer.is_resizable_by_js().to_ref() {
                    let memory = Object::get_property_isolate(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::from_handle_symbol(self.isolate.factory().array_buffer_wasm_memory_symbol()),
                    )
                    .to_handle_checked_2();
                    check!(is_wasm_memory_object(memory.deref_object()), c"IsWasmMemoryObject(*memory)");
                    self.write_varint_u8(wasm_memory_array_buffer_tag::RESIZABLE);
                    if !self
                        .write_js_receiver(DirectHandle::from_handle(
                            cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(memory),
                        ))
                        .from_maybe(Ptr::to(&mut false))
                    {
                        return nothing::<bool>();
                    }
                } else {
                    self.write_varint_u8(wasm_memory_array_buffer_tag::FIXED_LENGTH);
                    self.write_varint_usize(array_buffer.byte_length());
                }
            }
            return self.throw_if_out_of_memory();
        }
        let transfer_entry =
            self.array_buffer_transfer_map.find(DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        if !transfer_entry.is_null() {
            self.write_tag(serialization_tag::ARRAY_BUFFER_TRANSFER);
            self.write_varint_u32(*transfer_entry);
            return self.throw_if_out_of_memory();
        }
        if array_buffer.was_detached() {
            return self.throw_data_clone_error(MessageTemplate::DataCloneErrorDetachedArrayBuffer);
        }
        let byte_length = array_buffer.byte_length();
        if byte_length > u32::MAX as usize {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
            );
        }
        let is_resizable = array_buffer.is_resizable_by_js();
        if *is_resizable.to_ref() {
            self.write_tag(serialization_tag::RESIZABLE_ARRAY_BUFFER);
            self.write_varint_usize(byte_length);
            self.write_varint_usize(array_buffer.max_byte_length());
            self.write_raw_bytes(array_buffer.backing_store(), byte_length);
            return self.throw_if_out_of_memory();
        }
        if array_buffer.is_immutable() {
            if matches!(self.share_immutable_array_buffer, SharedImmutableArrayBufferMode::Enabled)
                && V8_FLAGS.js_postmessage_share_immutable_arraybuffer.to_value()
            {
                rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
                if backing_store.to_bool() {
                    let it = find_ptr_wrap_iter_3(
                        self.shared_immutable_backing_stores.begin_mut(),
                        self.shared_immutable_backing_stores.end_mut(),
                        backing_store.p(),
                    );
                    let id: u32;
                    if !eq_wrap_iter(it, self.shared_immutable_backing_stores.end_mut()) {
                        id = sub_wrap_iter(it, self.shared_immutable_backing_stores.begin_mut()) as u32;
                    } else {
                        id = self.shared_immutable_backing_stores.size() as u32;
                        self.shared_immutable_backing_stores.push_back_copy_7(backing_store.p());
                    }
                    self.write_tag(serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER);
                    self.write_varint_u32(id);
                    return self.throw_if_out_of_memory();
                }
            }
            self.write_tag(serialization_tag::IMMUTABLE_ARRAY_BUFFER);
        } else {
            self.write_tag(serialization_tag::ARRAY_BUFFER);
        }
        self.write_varint_usize(byte_length);
        self.write_raw_bytes(array_buffer.backing_store(), byte_length);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_wasm_module(&self, object: DirectHandle<WasmModuleObject>) -> Maybe<bool> {
        if self.delegate.is_null() {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_module_object(object),
            );
        }
        let transfer_id: Maybe<u32> = rt::same_bytes(((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
            .get_wasm_module_transfer_id)(
            self.delegate.raw(),
            self.isolate.raw() as *mut v8_isolate::Isolate,
            rt::same_bytes(Utils::to_local_wasm_module_object(object)),
        ));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        let mut id: u32 = 0;
        if transfer_id.to(id.p()) {
            self.write_tag(serialization_tag::WASM_MODULE_TRANSFER);
            self.write_varint_u32(id);
            return just(true);
        }
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_shared_object(&self, object: DirectHandle<HeapObject>) -> Maybe<bool> {
        if self.delegate.is_null() || !self.isolate.has_shared_space() {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(object),
            );
        }
        // The first time a shared object is serialized, a new conveyor is made. This
        // conveyor is used for every shared object in this serialization and
        // subsequent deserialization sessions. The embedder owns the lifetime of the
        // conveyor.
        if self.shared_object_conveyor.is_null() {
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            rt::object!(v8_conveyor = SharedValueConveyor::construct(v8_isolate));
            self.m().shared_object_conveyor = v8_conveyor.private.get();
            if !((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>()).adopt_shared_value_conveyor)(
                self.delegate.raw(),
                v8_isolate.raw(),
                v8_conveyor.raw(),
            ) {
                self.m().shared_object_conveyor = Ptr::null();
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return nothing::<bool>();
                }
                return nothing::<bool>();
            }
        }
        self.write_tag(serialization_tag::SHARED_OBJECT);
        self.write_varint_u32(self.shared_object_conveyor.persist(object.deref_heap_object()));
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_host_object(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        self.write_tag(serialization_tag::HOST_OBJECT);
        if self.delegate.is_null() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_error_js_function_js_object(
                            DirectHandle::from_handle(self.isolate.error_function()),
                            MessageTemplate::DataCloneError,
                            object,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        rt::same_bytes::<_, Maybe<bool>>(((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
            .write_host_object)(
            self.delegate.raw(),
            v8_isolate.raw(),
            rt::same_bytes(Utils::to_local_js_object(object)),
        ));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        self.throw_if_out_of_memory()
    }

    pub unsafe fn is_host_object(&self, js_object: DirectHandle<JSObject>) -> Maybe<bool> {
        if !self.has_custom_host_objects {
            return just(JSObject::get_embedder_field_count_with_map(js_object.map()) != 0);
        }
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        let result: Maybe<bool> = rt::same_bytes(((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>())
            .is_host_object)(
            self.delegate.raw(),
            v8_isolate.raw(),
            rt::same_bytes(Utils::to_local_js_object(js_object)),
        ));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        if self.out_of_memory {
            return self.throw_if_out_of_memory();
        }
        result
    }

    #[inline(never)]
    pub unsafe fn throw_data_clone_error_with_arg0(
        &self,
        index: MessageTemplate,
        arg0: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<bool> {
        let message: DirectHandle<String> = {
            let mut t = rt::room!([DirectHandle<Object, Handle<Object>>; 1]);
            MessageFormatter::format(
                self.isolate,
                index,
                if arg0.is_null() {
                    Vector::<DirectHandle<Object, Handle<Object>>>::new()
                } else {
                    t = [arg0];
                    vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::of(
                        t.p().raw(),
                    ))
                },
            )
        };
        if !self.delegate.is_null() {
            ((*self.delegate.cast::<Ptr<ValueSerializerDelegateVtable>>()).throw_data_clone_error)(
                self.delegate.raw(),
                rt::same_bytes(Utils::to_local_string(message)),
            );
        } else {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_error_js_function_string(
                            DirectHandle::from_handle(self.isolate.error_function()),
                            message,
                            DirectHandle::new(),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
        nothing::<bool>()
    }
}

impl ValueDeserializer {
    pub unsafe fn read_js_array_buffer(
        &self,
        is_shared: SharedFlag,
        is_resizable: ResizableFlag,
        is_immutable: bool,
    ) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        if *is_shared.to_ref() {
            let mut clone_id: u32 = 0;
            let mut sab_value = Local::<SharedArrayBuffer>::new();
            if !self.read_varint_u32().to(clone_id.p())
                || self.delegate.is_null()
                || !rt::same_bytes::<_, MaybeLocal<SharedArrayBuffer>>(((*self
                    .delegate
                    .cast::<Ptr<ValueDeserializerDelegateVtable>>())
                .get_shared_array_buffer_from_id)(
                    self.delegate.raw(),
                    self.isolate.raw() as *mut v8_isolate::Isolate,
                    clone_id,
                ))
                .to_local(sab_value.p())
            {
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            let mut array_buffer = Utils::open_direct_handle_shared_array_buffer(sab_value.deref());
            self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
            rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
            if backing_store.to_bool() && backing_store.is_wasm_memory() {
                JSReceiver::set_integrity_level(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                    FROZEN,
                    ShouldThrow::DontThrow,
                )
                .check();
                let mut resizable_subtag: u8 = 0;
                if !self.read_varint_u8().to(resizable_subtag.p()) {
                    return MaybeDirectHandle::new();
                }
                if resizable_subtag == wasm_memory_array_buffer_tag::RESIZABLE {
                    array_buffer.set_is_resizable_by_js(ResizableFlag::new(true));
                    // GSABs don't use byte_length getter; avoid DCHECK from firing.
                    array_buffer.set_byte_length(0);
                    let mut wasm_memory_obj = DirectHandle::<Object, Handle<Object>>::new();
                    if !self.read_object().to_handle_direct_handle_ptr(wasm_memory_obj.p()) {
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
                    cast::<WasmMemoryObject, Object, _, Tagged<WasmMemoryObject>>(wasm_memory_obj.deref_object())
                        .fix_up_resizable_array_buffer(array_buffer.deref());
                    Object::set_property_isolate(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::from_handle_symbol(self.isolate.factory().array_buffer_wasm_memory_symbol()),
                        wasm_memory_obj,
                        StoreOrigin::MaybeKeyed,
                        nothing::<ShouldThrow>(),
                    )
                    .check();
                } else if resizable_subtag == wasm_memory_array_buffer_tag::FIXED_LENGTH {
                    let mut byte_length: usize = 0;
                    if !self.read_varint_usize().to(byte_length.p()) {
                        return MaybeDirectHandle::new();
                    }
                    if byte_length > array_buffer.byte_length() {
                        return MaybeDirectHandle::new();
                    }
                    array_buffer.set_byte_length(byte_length);
                    array_buffer.set_max_byte_length(byte_length);
                } else {
                    return MaybeDirectHandle::new();
                }
            }
            return MaybeDirectHandle::from_direct_handle(array_buffer);
        }
        let mut byte_length: usize = 0;
        if !self.read_size_t(byte_length.p()) {
            return MaybeDirectHandle::new();
        }
        let mut max_byte_length = byte_length;
        if *is_resizable.to_ref() {
            if !self.read_size_t(max_byte_length.p()) {
                return MaybeDirectHandle::new();
            }
            if byte_length > max_byte_length {
                return MaybeDirectHandle::new();
            }
        }
        if byte_length > rt::ptr_diff(self.end, self.position) as usize {
            return MaybeDirectHandle::new();
        }
        let result =
            MaybeDirectHandle::from_maybe_handle(self.isolate.factory().new_js_array_buffer_and_backing_store_usize(
                byte_length,
                max_byte_length,
                InitializedFlag::new(false),
                if *is_resizable.to_ref() { ResizableFlag::new(true) } else { ResizableFlag::new(false) },
                AllocationType::Young,
            ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            return result;
        }
        if is_immutable {
            array_buffer.make_immutable(self.isolate);
        }
        if byte_length > 0 {
            rt::memcpy(array_buffer.backing_store(), self.position.cast::<rt::c_void>(), byte_length);
        }
        self.m().position = self.position.add(byte_length);
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }
}

impl ValueDeserializer {
    pub unsafe fn read_wasm_module_transfer(&self) -> MaybeDirectHandle<JSObject> {
        let mut transfer_id: u32 = 0;
        let mut module_value = Local::<Value>::new();
        if !self.read_varint_u32().to(transfer_id.p())
            || self.delegate.is_null()
            || !rt::same_bytes::<_, MaybeLocal<v8_wasm::WasmModuleObject>>(((*self
                .delegate
                .cast::<Ptr<ValueDeserializerDelegateVtable>>())
            .get_wasm_module_from_id)(
                self.delegate.raw(),
                self.isolate.raw() as *mut v8_isolate::Isolate,
                transfer_id,
            ))
            .to_local_2(module_value.p())
        {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let module = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            module_value.deref().cast(),
        ));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(module));
        MaybeDirectHandle::from_direct_handle(module)
    }
}

impl ValueDeserializer {
    pub unsafe fn read_shared_object(&self) -> MaybeDirectHandle<HeapObject> {
        stack_check!(self.isolate, MaybeDirectHandle::<HeapObject>::new());
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut shared_object_id: u32 = 0;
        if !self.read_varint_u32().to(shared_object_id.p()) {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        if self.delegate.is_null() {
            throw_deserialization_exception_if_none_pending(self.isolate);
            return MaybeDirectHandle::new();
        }
        if self.shared_object_conveyor.is_null() {
            let conveyor = Ptr::new(((*self.delegate.cast::<Ptr<ValueDeserializerDelegateVtable>>())
                .get_shared_value_conveyor)(
                self.delegate.raw(), self.isolate.raw() as *mut v8_isolate::Isolate
            ));
            if conveyor.is_null() {
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            self.m().shared_object_conveyor = conveyor.private.get();
        }
        let shared_object = <DirectHandle<HeapObject>>::with_object_heap_object(
            self.shared_object_conveyor.get_persisted(shared_object_id),
            self.isolate,
        );
        self.add_object_with_id(id, cast::<JSReceiver, HeapObject, _, _>(shared_object));
        MaybeDirectHandle::from_direct_handle(shared_object)
    }

    pub unsafe fn read_host_object(&self) -> MaybeDirectHandle<JSObject> {
        if self.delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        stack_check!(self.isolate, MaybeDirectHandle::<JSObject>::new());
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        let mut object = Local::<v8_object::Object>::new();
        if !rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(((*self
            .delegate
            .cast::<Ptr<ValueDeserializerDelegateVtable>>())
        .read_host_object)(
            self.delegate.raw(), v8_isolate.raw()
        ))
        .to_local(object.p())
        {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let js_object =
            cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(object.deref()));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(js_object));
        MaybeDirectHandle::from_direct_handle(js_object)
    }
}

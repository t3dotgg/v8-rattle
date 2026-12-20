// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-arraybuffer.cc
// What libv8.so has in another form than src/builtins/builtins_arraybuffer.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;

/// Tries to allocate a BackingStore given the input configuration. Either
/// returns the BackingStore or a message template that should be thrown as
/// range_error.
pub unsafe fn try_allocate_backing_store(
    isolate: *mut Isolate,
    shared: SharedFlag,
    resizable: ResizableFlag,
    length: DirectHandle<Object>,
    max_length: DirectHandle<Object>,
    initialized: InitializedFlag,
) -> PairBackingStore {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    let mut byte_length: usize = 0;
    let mut max_byte_length: usize = 0;
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new());
    let object = Isolate::array_buffer_allocator(isolate) as *const ArrayBufferAllocator;
    let max_allocatable: usize = ((**(object as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(object);
    const { assert!(JSArrayBuffer::MAX_BYTE_LENGTH == JSTypedArray::MAX_BYTE_LENGTH) };
    if !try_number_to_size(length.deref_object(), &raw mut byte_length) || byte_length > max_allocatable {
        return PairBackingStore::with_u1_mutrtcvoid_message_template_move(
            &mut std::ptr::null_mut::<rt::c_void>(),
            MessageTemplate::InvalidArrayBufferLength,
        );
    }
    if !*ResizableFlag::to_bool(&raw const resizable) {
        unique_ptr::<BackingStore, default_delete<BackingStore>>::assign_move_unique_ptr(
            &raw mut backing_store,
            &mut rt::scoped(BackingStore::allocate(isolate, byte_length, shared, initialized)).0,
        );
    } else {
        if !try_number_to_size(max_length.deref_object(), &raw mut max_byte_length) || max_byte_length > max_allocatable
        {
            return PairBackingStore::with_u1_mutrtcvoid_message_template_move(
                &mut std::ptr::null_mut::<rt::c_void>(),
                MessageTemplate::InvalidArrayBufferMaxLength,
            );
        }
        if byte_length > max_byte_length {
            return PairBackingStore::with_u1_mutrtcvoid_message_template_move(
                &mut std::ptr::null_mut::<rt::c_void>(),
                MessageTemplate::InvalidArrayBufferMaxLength,
            );
        }
        let mut page_size: usize = 0;
        let mut initial_pages: usize = 0;
        let mut max_pages: usize = 0;
        let maybe_range_error = JSArrayBuffer::get_resizable_backing_store_page_configuration_impl(
            isolate,
            byte_length,
            max_byte_length,
            &raw mut page_size,
            &raw mut initial_pages,
            &raw mut max_pages,
        );
        if maybe_range_error.base.base.base.base.base.has_value() {
            return PairBackingStore::with_u1_mutrtcvoid_message_template(
                &mut std::ptr::null_mut::<rt::c_void>(),
                *optional::<MessageTemplate>::value(&raw const maybe_range_error),
            );
        }
        unique_ptr::<BackingStore, default_delete<BackingStore>>::assign_move_unique_ptr(
            &raw mut backing_store,
            &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                isolate,
                byte_length,
                max_byte_length,
                page_size,
                initial_pages,
                max_pages,
                WasmMemoryFlag::NotWasm,
                shared,
                HasGuardRegions::new(false),
            ))
            .0,
        );
    }
    // Range errors bailed out earlier; only the failing allocation needs to be
    // caught here.
    if !backing_store.to_bool() {
        return PairBackingStore::with_u1_mutrtcvoid_message_template_move(
            &mut std::ptr::null_mut::<rt::c_void>(),
            MessageTemplate::ArrayBufferAllocationFailed,
        );
    }
    PairBackingStore::with_u1_backing_store(&raw mut backing_store, NULLOPT_STATIC.p())
}

pub unsafe fn array_buffer_transfer(
    isolate: *mut Isolate,
    array_buffer: DirectHandle<JSArrayBuffer>,
    new_length: DirectHandle<Object>,
    preserve_resizability: PreserveResizability,
    method_name: *const i8,
) -> TaggedObject {
    let object = Isolate::array_buffer_allocator(isolate) as *const ArrayBufferAllocator;
    let max_allocatable: usize = ((**(object as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(object);
    // 2. If IsSharedArrayBuffer(arrayBuffer) is true, throw a TypeError
    // exception.
    if *SharedFlag::value_move(&mut JSArrayBuffer::is_shared(array_buffer.arrow().arrow().arrow())) != false {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_string::<DirectHandle<JSArrayBuffer>, JSArrayBuffer>(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        AllocationType::Young,
                    ),
                    array_buffer,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut new_byte_length: usize = 0;
    if is_undefined_object(new_length.deref_object()) {
        // 3. If newLength is undefined, then
        //   a. Let newByteLength be arrayBuffer.[[ArrayBufferByteLength]].
        new_byte_length = JSArrayBuffer::get_byte_length(array_buffer.arrow().arrow().arrow());
    } else {
        // 4. Else,
        //   a. Let newByteLength be ? ToIndex(newLength).
        let mut number_new_byte_length = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_3!(
            &raw mut number_new_byte_length,
            Object::to_integer_direct_handle(isolate, new_length),
            isolate
        );
        if Object::number_value_object(number_new_byte_length.deref_object()) < 0.0 {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayBufferLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if !try_number_to_size(number_new_byte_length.deref_object(), &raw mut new_byte_length)
            || new_byte_length > max_allocatable
        {
            throw_new_error_return_failure_2!(isolate, method_name);
        }
    }
    // 5. If IsDetachedBuffer(arrayBuffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.arrow().arrow().arrow()) {
        throw_new_error_return_failure!(isolate, method_name);
    }
    if JSArrayBuffer::is_immutable(array_buffer.arrow().arrow().arrow()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let resizable: ResizableFlag;
    let new_max_byte_length: usize;
    if matches!(preserve_resizability, PreserveResizability::PreserveResizability)
        && *ResizableFlag::to_bool(&JSArrayBuffer::is_resizable_by_js(array_buffer.arrow().arrow().arrow()))
    {
        // 6. If preserveResizability is preserve-resizability and
        //    IsResizableArrayBuffer(arrayBuffer) is true, then
        //   a. Let newMaxByteLength be arrayBuffer.[[ArrayBufferMaxByteLength]].
        new_max_byte_length = JSArrayBuffer::max_byte_length(array_buffer.arrow().arrow().arrow());
        resizable = ResizableFlag::new(true);
    } else {
        // 7. Else,
        //   a. Let newMaxByteLength be empty.
        new_max_byte_length = new_byte_length;
        resizable = ResizableFlag::new(false);
    }
    // 8. If arrayBuffer.[[ArrayBufferDetachKey]] is not undefined, throw a
    //     type_error exception.
    if !is_undefined_object(JSArrayBuffer::detach_key_with_isolate(array_buffer.arrow().arrow().arrow(), isolate))
        || !JSArrayBuffer::is_detachable(array_buffer.arrow().arrow().arrow())
    {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(
                    Isolate::factory(isolate),
                    MessageTemplate::DataCloneErrorNonDetachableArrayBuffer,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // After this point the steps are not observable and are performed out of
    // spec order.

    // Case 1: We don't need a BackingStore.
    let result_buffer: DirectHandle<JSArrayBuffer> = if new_byte_length == 0
        && !*ResizableFlag::to_bool(&raw const resizable)
    {
        // 15. Perform ! DetachArrayBuffer(arrayBuffer).
        JSArrayBuffer::detach(array_buffer, false, DirectHandle::<Object>::new()).check();
        // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
        //    newMaxByteLength).
        //
        // Nothing to do for steps 10-14.
        DirectHandle::<JSArrayBuffer>::from_handle(
            Factory::new_js_array_buffer_and_backing_store_usize(
                Isolate::factory(isolate),
                0,
                new_max_byte_length,
                InitializedFlag::new(false),
                resizable,
                AllocationType::Young,
            )
            .to_handle_checked(),
        )
    } else {
        // Case 2: We can reuse the same BackingStore.
        rt::scoped!(
            shared_ptr<BackingStore>,
            from_backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
        );
        if from_backing_store.to_bool()
            && !*ResizableFlag::to_bool(&BackingStore::is_resizable_by_js(from_backing_store.arrow()))
            && !*ResizableFlag::to_bool(&raw const resizable)
            && new_byte_length == JSArrayBuffer::get_byte_length(array_buffer.arrow().arrow().arrow())
        {
            // TODO(syg): Consider realloc when the default ArrayBuffer allocator's
            // Reallocate does better than copy.
            //
            // See https://crbug.com/330575496#comment27

            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::<Object>::new()).check();
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            DirectHandle::<JSArrayBuffer>::from_handle(Factory::new_js_array_buffer(
                Isolate::factory(isolate),
                <shared_ptr<BackingStore>>::new_move(&raw mut from_backing_store),
                AllocationType::Young,
            ))
        } else {
            // Case 3: We can't reuse the same BackingStore. Copy the buffer.

            if new_byte_length > new_max_byte_length {
                return Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayBufferLength)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            let mut new_buffer = DirectHandle::<JSArrayBuffer>::new();
            let result = MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(
                Factory::new_js_array_buffer_and_backing_store_usize(
                    Isolate::factory(isolate),
                    new_byte_length,
                    new_max_byte_length,
                    InitializedFlag::new(false),
                    resizable,
                    AllocationType::Young,
                ),
            );
            if !result.to_handle(&raw mut new_buffer) {
                return Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(
                            Isolate::factory(isolate),
                            MessageTemplate::ArrayBufferAllocationFailed,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            // 10. Let copyLength be min(newByteLength,
            //    arrayBuffer.[[ArrayBufferByteLength]]).
            //
            // (Size comparison is done manually below instead of using min.)

            // 11. Let fromBlock be arrayBuffer.[[ArrayBufferData]].
            let from_data = JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()) as *mut u8;
            // 12. Let toBlock be newBuffer.[[ArrayBufferData]].
            let to_data = JSArrayBuffer::backing_store(new_buffer.arrow().arrow().arrow()) as *mut u8;
            // 13. Perform CopyDataBlockBytes(toBlock, 0, fromBlock, 0, copyLength).
            // 14. NOTE: Neither creation of the new Data Block nor copying from the
            // old
            //     Data Block are observable. Implementations reserve the right to
            //     implement this method as a zero-copy move or a realloc.
            let from_byte_length = JSArrayBuffer::get_byte_length(array_buffer.arrow().arrow().arrow());
            if new_byte_length <= from_byte_length {
                copy_bytes::<u8>(to_data, from_data, new_byte_length);
            } else {
                copy_bytes::<u8>(to_data, from_data, from_byte_length);
                rt::memset(
                    to_data.add(from_byte_length) as *mut rt::c_void,
                    0i32,
                    new_byte_length.wrapping_sub(from_byte_length),
                );
            }
            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::<Object>::new()).check();
            new_buffer
        }
    };
    if matches!(preserve_resizability, PreserveResizability::ToImmutable) {
        JSArrayBuffer::make_immutable(result_buffer.arrow().arrow().arrow(), isolate);
    }
    // 16. Return newBuffer.
    TaggedObject::from_tagged_impl(result_buffer.deref().base.base)
}

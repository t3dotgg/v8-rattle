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
    isolate: Ptr<Isolate>,
    shared: SharedFlag,
    resizable: ResizableFlag,
    length: DirectHandle<Object, Handle<Object>>,
    max_length: DirectHandle<Object, Handle<Object>>,
    initialized: InitializedFlag,
) -> PairBackingStore {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    let mut byte_length: usize = 0;
    let mut max_byte_length: usize = 0;
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new());
    let object = isolate.array_buffer_allocator();
    let max_allocatable: usize =
        ((*object.cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(object.raw());
    const { assert!(JSArrayBuffer::MAX_BYTE_LENGTH == JSTypedArray::MAX_BYTE_LENGTH) };
    if !try_number_to_size(length.deref_object(), byte_length.p()) || byte_length > max_allocatable {
        return PairBackingStore::with_u1_backing_store_move(
            Ptr::to(&mut Ptr::null()),
            MessageTemplate::InvalidArrayBufferLength,
        );
    }
    if !*resizable.to_ref() {
        backing_store.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(BackingStore::allocate(isolate, byte_length, shared, initialized)).0,
        ));
    } else {
        if !try_number_to_size(max_length.deref_object(), max_byte_length.p()) || max_byte_length > max_allocatable {
            return PairBackingStore::with_u1_backing_store_move(
                Ptr::to(&mut Ptr::null()),
                MessageTemplate::InvalidArrayBufferMaxLength,
            );
        }
        if byte_length > max_byte_length {
            return PairBackingStore::with_u1_backing_store_move(
                Ptr::to(&mut Ptr::null()),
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
            page_size.p(),
            initial_pages.p(),
            max_pages.p(),
        );
        if maybe_range_error.has_value() {
            return PairBackingStore::with_u1_backing_store(Ptr::to(&mut Ptr::null()), *maybe_range_error.value());
        }
        backing_store.assign_move::<(), (), ()>(Ptr::to(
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
        ));
    }
    // Range errors bailed out earlier; only the failing allocation needs to be
    // caught here.
    if !backing_store.to_bool() {
        return PairBackingStore::with_u1_backing_store_move(
            Ptr::to(&mut Ptr::null()),
            MessageTemplate::ArrayBufferAllocationFailed,
        );
    }
    PairBackingStore::with_u1_nullopt_t(backing_store.p(), NULLOPT_STATIC.p())
}

pub unsafe fn array_buffer_transfer(
    isolate: Ptr<Isolate>,
    array_buffer: DirectHandle<JSArrayBuffer>,
    new_length: DirectHandle<Object, Handle<Object>>,
    preserve_resizability: PreserveResizability,
    method_name: Ptr<i8>,
) -> TaggedObject {
    let object = isolate.array_buffer_allocator();
    let max_allocatable: usize =
        ((*object.cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(object.raw());
    // 2. If IsSharedArrayBuffer(arrayBuffer) is true, throw a TypeError
    // exception.
    if *Ptr::to(&mut array_buffer.is_shared()).value_move() != false {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_array_buffer_direct_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        array_buffer,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut new_byte_length: usize = 0;
    if is_undefined_object(new_length.deref_object()) {
        // 3. If newLength is undefined, then
        //   a. Let newByteLength be arrayBuffer.[[ArrayBufferByteLength]].
        new_byte_length = array_buffer.get_byte_length();
    } else {
        // 4. Else,
        //   a. Let newByteLength be ? ToIndex(newLength).
        let mut number_new_byte_length = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_3!(
            isolate,
            number_new_byte_length.p(),
            Object::to_integer_direct_handle(isolate, new_length)
        );
        if Object::number_value_object(number_new_byte_length.deref_object()) < 0.0 {
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
        }
        if !try_number_to_size(number_new_byte_length.deref_object(), new_byte_length.p())
            || new_byte_length > max_allocatable
        {
            throw_new_error_return_failure!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidArrayBufferResizeLength,
                    isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
                )
            );
        }
    }
    // 5. If IsDetachedBuffer(arrayBuffer) is true, throw a TypeError exception.
    if array_buffer.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayDetachedErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    if array_buffer.is_immutable() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayImmutableBufferErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    let resizable: ResizableFlag;
    let new_max_byte_length: usize;
    if matches!(preserve_resizability, PreserveResizability::PreserveResizability)
        && *array_buffer.is_resizable_by_js().to_ref()
    {
        // 6. If preserveResizability is preserve-resizability and
        //    IsResizableArrayBuffer(arrayBuffer) is true, then
        //   a. Let newMaxByteLength be arrayBuffer.[[ArrayBufferMaxByteLength]].
        new_max_byte_length = array_buffer.max_byte_length();
        resizable = ResizableFlag::new(true);
    } else {
        // 7. Else,
        //   a. Let newMaxByteLength be empty.
        new_max_byte_length = new_byte_length;
        resizable = ResizableFlag::new(false);
    }
    // 8. If arrayBuffer.[[ArrayBufferDetachKey]] is not undefined, throw a
    //     type_error exception.
    if !is_undefined_object(array_buffer.detach_key_with_isolate(isolate)) || !array_buffer.is_detachable() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error(MessageTemplate::DataCloneErrorNonDetachableArrayBuffer)
        );
    }
    // After this point the steps are not observable and are performed out of
    // spec order.

    // Case 1: We don't need a BackingStore.
    let result_buffer: DirectHandle<JSArrayBuffer> = if new_byte_length == 0 && !*resizable.to_ref() {
        // 15. Perform ! DetachArrayBuffer(arrayBuffer).
        JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
        // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
        //    newMaxByteLength).
        //
        // Nothing to do for steps 10-14.
        <DirectHandle<JSArrayBuffer>>::from_handle(
            isolate
                .factory()
                .new_js_array_buffer_and_backing_store_usize(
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
        rt::scoped!(shared_ptr<BackingStore>, from_backing_store = array_buffer.get_backing_store());
        if from_backing_store.to_bool()
            && !*from_backing_store.is_resizable_by_js().to_ref()
            && !*resizable.to_ref()
            && new_byte_length == array_buffer.get_byte_length()
        {
            // TODO(syg): Consider realloc when the default ArrayBuffer allocator's
            // Reallocate does better than copy.
            //
            // See https://crbug.com/330575496#comment27

            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            <DirectHandle<JSArrayBuffer>>::from_handle(
                isolate
                    .factory()
                    .new_js_array_buffer(shared_ptr::new_move(from_backing_store.p()), AllocationType::Young),
            )
        } else {
            // Case 3: We can't reuse the same BackingStore. Copy the buffer.

            if new_byte_length > new_max_byte_length {
                throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayBufferLength));
            }
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            let mut new_buffer = <DirectHandle<JSArrayBuffer>>::new();
            let result =
                MaybeDirectHandle::from_maybe_handle(isolate.factory().new_js_array_buffer_and_backing_store_usize(
                    new_byte_length,
                    new_max_byte_length,
                    InitializedFlag::new(false),
                    resizable,
                    AllocationType::Young,
                ));
            if !result.to_handle(new_buffer.p()) {
                throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::ArrayBufferAllocationFailed));
            }
            // 10. Let copyLength be min(newByteLength,
            //    arrayBuffer.[[ArrayBufferByteLength]]).
            //
            // (Size comparison is done manually below instead of using min.)

            // 11. Let fromBlock be arrayBuffer.[[ArrayBufferData]].
            let from_data = array_buffer.backing_store().cast::<u8>();
            // 12. Let toBlock be newBuffer.[[ArrayBufferData]].
            let to_data = new_buffer.backing_store().cast::<u8>();
            // 13. Perform CopyDataBlockBytes(toBlock, 0, fromBlock, 0, copyLength).
            // 14. NOTE: Neither creation of the new Data Block nor copying from the
            // old
            //     Data Block are observable. Implementations reserve the right to
            //     implement this method as a zero-copy move or a realloc.
            let from_byte_length = array_buffer.get_byte_length();
            if new_byte_length <= from_byte_length {
                copy_bytes(to_data, from_data, new_byte_length);
            } else {
                copy_bytes(to_data, from_data, from_byte_length);
                rt::memset(
                    to_data.add(from_byte_length).cast::<rt::c_void>(),
                    0i32,
                    new_byte_length.wrapping_sub(from_byte_length),
                );
            }
            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::detach(array_buffer, false, DirectHandle::new()).check();
            new_buffer
        }
    };
    if matches!(preserve_resizability, PreserveResizability::ToImmutable) {
        result_buffer.make_immutable(isolate);
    }
    // 16. Return newBuffer.
    TaggedObject::from_tagged_impl(result_buffer.deref().base.base)
}

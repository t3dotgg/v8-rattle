// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/streaming-decoder.cc, src/wasm/streaming-decoder.h
// What libv8.so has in another form than src/wasm/streaming_decoder.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_func_2_2};

/// The StreamingDecoder takes a sequence of byte arrays, each received by a call
/// of {OnBytesReceived}, and extracts the bytes which belong to section payloads
/// and function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingDecoder {
    pub vptr: *const rt::Table,
    pub stream_state: StreamState,
    pub processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    pub failed_processor: unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>,
    pub state: unique_ptr<DecodingState, default_delete<DecodingState>>,
    pub section_buffers: VectorSectionBuffer,
    pub code_section_processed: bool,
    pub module_offset: u32,
    pub full_wire_bytes: VectorU8Vector,
    pub has_compiled_module_bytes: bool,
    pub url: shared_ptr<string>,
    pub more_functions_can_be_serialized_callback:
        function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>,
}

impl StreamingDecoder {
    #[inline]
    pub unsafe fn set_more_functions_can_be_serialized_callback(
        this: *mut Self,
        callback: *mut function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>,
    ) {
        function::assign_move(&raw mut (*this).more_functions_can_be_serialized_callback, callback);
    }
}

impl StreamingDecoder {
    /// If `can_finish_synchronously` is true, successful cached-module
    /// deserialization via `caching_callback` may invoke the completion callback
    /// synchronously on the current stack (when allowed on the Isolate);
    /// otherwise completion is always deferred to a foreground task.
    pub unsafe fn finish(
        this: *mut Self,
        caching_callback: *const function<
            __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>,
        >,
        can_finish_synchronously: bool,
    ) {
        trace_streaming!(c"Finish\n".as_ptr());
        // {Finish} should not be called after {Finish} or {Abort}.
        // We check for those explicitly to understand failures like
        // https://crbug.com/462888125 better.
        let _cmp = cmp_ne_impl_stream_state(StreamState::Finished, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kFinished != stream_state_");
        let _cmp = cmp_ne_impl_stream_state(StreamState::Aborted, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kAborted != stream_state_");
        // If {Finish} is called after {NotifyCompilationDiscarded}, this is probably
        // just unfortunate timing (the user navigating away while the stream
        // finishes).
        if matches!((*this).stream_state, StreamState::Discarded) {
            return;
        }
        // Do not update the stream state yet (to `Finished`), as we will feed back
        // the wire bytes into `on_bytes_received` if deserialization fails below.
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        check_eq_4!(
            eq_unique_ptr((*this).processor, ptr::null_mut()),
            !eq_unique_ptr((*this).failed_processor, ptr::null_mut()),
            c"processor_ == nullptr == failed_processor_ != nullptr"
        );
        // If we just finished actual decoding and the byte stream ended too early,
        // the rest of this function should not see "ok()", so mark the failure now.
        // If we have cached compiled bytes, then actual decoding was skipped before,
        // so in that case we shouldn't report an error yet.
        if !(*this).has_compiled_module_bytes
            && Self::ok(this)
            && !DecodingState::dyn_is_finishing_allowed((*this).state.arrow())
        {
            Self::fail(this);
        }
        // Create a final copy of the overall wire bytes; this will finally be
        // transferred and stored in the NativeModule.
        rt::scoped!(UniqueArray<u8, *const u8>, bytes_copy = UniqueArray::<u8, *const u8>::new());
        let mut total_length: usize = 0;
        if !vector::empty(VectorU8Vector::back_mut(&raw mut (*this).full_wire_bytes)) {
            for bytes in rt::each(
                VectorU8Vector::begin_mut(&raw mut (*this).full_wire_bytes).__i,
                VectorU8Vector::end_mut(&raw mut (*this).full_wire_bytes).__i,
            ) {
                total_length = total_length.wrapping_add(vector::size(bytes));
            }
            if Self::ok(this) {
                // {DecodeSectionLength} enforces this with graceful error reporting.
                check_le!(total_length, max_module_size(), c"total_length <= max_module_size()");
            }
            let mut all_bytes = rt::room!(UniqueArray<u8>);
            UniqueArray::new_for_overwrite(&raw mut all_bytes, total_length);
            let _all_bytes = rt::guard(&raw mut all_bytes);
            let mut ptr = <UniqueArray<u8>>::begin_u8(&raw const all_bytes);
            for bytes in rt::each(
                VectorU8Vector::begin_mut(&raw mut (*this).full_wire_bytes).__i,
                VectorU8Vector::end_mut(&raw mut (*this).full_wire_bytes).__i,
            ) {
                rt::memcpy(ptr as *mut rt::c_void, vector::data_mut(bytes) as *const rt::c_void, vector::size(bytes));
                ptr = ptr.add(vector::size(bytes));
            }
            UniqueArray::<u8, *const u8>::assign_2(&raw mut bytes_copy, &raw mut all_bytes);
        }
        // If we have a caching callback, then get the serialized module now via the
        // callback and try to deserialize it.
        if Self::ok(this) && function::to_bool(caching_callback) {
            // Check that the embedder did call `set_has_compiled_module_bytes` before.
            if !(*this).has_compiled_module_bytes {
                fatal!(c"When passing a caching callback, you should have called SetHasCompiledModuleBytes before to avoid compilation during streaming");
            }
            let mut caching_interface = CachingInterface::new(this, &raw mut bytes_copy, can_finish_synchronously);
            // Call the embedder.
            function::call_2(caching_callback, &raw mut caching_interface.base);
            if caching_interface.did_deserialize {
                return;
            }
            // If we did not deserialize then `wire_bytes` still holds our owned copy.
            // The embedder did not provide a cached module or deserialization failed.
            // Restart decoding using |bytes_copy|.
            // Reset {full_wire_bytes} to a single empty vector.
            VectorU8Vector::assign(
                &raw mut (*this).full_wire_bytes,
                initializer_list::<vector<u8, allocator<u8>>>::of(&rt::scoped([vector::<u8, allocator<u8>>::new()]).0),
            );
            (*this).has_compiled_module_bytes = false;
            Self::on_bytes_received(this, vector_of_ref(&raw mut bytes_copy));
            // The decoder has received all wire bytes; fall through and finish.
        }
        // Update the stream state now to disallow further calls to {Finish} or
        // {Abort}.
        let _cmp = cmp_eq_impl_stream_state(StreamState::ReceivingBytes, (*this).stream_state);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        (*this).stream_state = StreamState::Finished;
        if Self::ok(this) && !DecodingState::dyn_is_finishing_allowed((*this).state.arrow()) {
            // The byte stream ended too early, we report an error.
            Self::fail(this);
        }
        // Reset the processor field before calling {on_finished_stream} so any
        // subsequent {Abort} while the foreground completion task is pending is a
        // no-op.
        let failed = !Self::ok(this);
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(if failed { &raw mut (*this).failed_processor } else { &raw mut (*this).processor }));
        {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            StreamingProcessor::on_finished_stream(
                processor.arrow(),
                {
                    UniqueArray::construct(t.p(), &raw mut bytes_copy);
                    t.live()
                },
                failed,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterfaceVtable {
    pub get_wire_bytes: unsafe extern "C" fn(*const CachingInterface) -> span<u8, *const u8>,
    pub set_cached_compiled_module_bytes: unsafe extern "C" fn(*mut CachingInterface, span<u8, *const u8>) -> bool,
}

unsafe extern "C" fn caching_interface_vtable_get_wire_bytes(p0: *const CachingInterface) -> span<u8, *const u8> {
    CachingInterface::get_wire_bytes(p0)
}

unsafe extern "C" fn caching_interface_vtable_set_cached_compiled_module_bytes(
    p0: *mut CachingInterface,
    p1: span<u8, *const u8>,
) -> bool {
    CachingInterface::set_cached_compiled_module_bytes(p0, p1)
}

pub static CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<CachingInterfaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CachingInterfaceVtable {
        get_wire_bytes: caching_interface_vtable_get_wire_bytes,
        set_cached_compiled_module_bytes: caching_interface_vtable_set_cached_compiled_module_bytes,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMoreFunctionsCanBeSerializedCallback {
    pub base: CompilationEventCallback,
    pub native_module: weak_ptr<NativeModule>,
    pub callback: function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>,
    pub cache_count: i32,
}

impl CallMoreFunctionsCanBeSerializedCallback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut native_module: weak_ptr<NativeModule>,
        callback: *mut function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        *(this as *mut CompilationEventCallback) = CompilationEventCallback::new();
        (*this).base.vptr = rt::table!(CALL_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_VTABLE);
        (*this).native_module = weak_ptr::new_move(&raw mut native_module);
        (*this).callback = function::new_move(callback);
        (*this).cache_count = 0;
        // As a baseline we also count the modules that could be cached but
        // never reach the threshold.
        {
            rt::scoped!(shared_ptr<NativeModule>, module = weak_ptr::lock(&raw const (*this).native_module));
            if module.to_bool() {
                DelayedCounterUpdates::add_sample(
                    NativeModule::counter_updates(module.arrow()),
                    rt::MemberFn::new(Counters::wasm_cache_count as unsafe fn(*mut Counters) -> *mut Histogram),
                    0,
                );
            }
        }
    }
}

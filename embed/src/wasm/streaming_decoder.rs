// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/streaming-decoder.cc, src/wasm/streaming-decoder.h
// What libv8.so has in another form than src/wasm/streaming_decoder.rs, or alone.

use super::*;
use crate::lib::functional::function_10_2;

impl StreamingDecoder {
    /// If `can_finish_synchronously` is true, successful cached-module
    /// deserialization via `caching_callback` may invoke the completion callback
    /// synchronously on the current stack (when allowed on the Isolate);
    /// otherwise completion is always deferred to a foreground task.
    pub unsafe fn finish(
        &self,
        caching_callback: Ptr<function_10_2<ModuleCachingInterface>>,
        can_finish_synchronously: bool,
    ) {
        trace_streaming!(c"Finish\n".p());
        // {Finish} should not be called after {Finish} or {Abort}.
        // We check for those explicitly to understand failures like
        // https://crbug.com/462888125 better.
        let _cmp = !matches!(self.stream_state, StreamState::Finished);
        rt::check!(_cmp, v8_fatal, c"StreamState::kFinished != stream_state_");
        let _cmp = !matches!(self.stream_state, StreamState::Aborted);
        rt::check!(_cmp, v8_fatal, c"StreamState::kAborted != stream_state_");
        // If {Finish} is called after {NotifyCompilationDiscarded}, this is probably
        // just unfortunate timing (the user navigating away while the stream
        // finishes).
        if matches!(self.stream_state, StreamState::Discarded) {
            return;
        }
        // Do not update the stream state yet (to `Finished`), as we will feed back
        // the wire bytes into `on_bytes_received` if deserialization fails below.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        check_eq!(
            eq_unique_ptr(self.processor, Ptr::null()),
            !eq_unique_ptr(self.failed_processor, Ptr::null()),
            c"processor_ == nullptr == failed_processor_ != nullptr"
        );
        // If we just finished actual decoding and the byte stream ended too early,
        // the rest of this function should not see "ok()", so mark the failure now.
        // If we have cached compiled bytes, then actual decoding was skipped before,
        // so in that case we shouldn't report an error yet.
        if !self.has_compiled_module_bytes && self.ok() && !self.state.dyn_is_finishing_allowed() {
            self.fail();
        }
        // Create a final copy of the overall wire bytes; this will finally be
        // transferred and stored in the NativeModule.
        rt::scoped!(UniqueArray<u8>, bytes_copy = UniqueArray::<u8>::new());
        let mut total_length: usize = 0;
        if !self.full_wire_bytes.back_mut().empty() {
            for bytes in rt::each(self.full_wire_bytes.begin_mut().__i, self.full_wire_bytes.end_mut().__i) {
                total_length = total_length.wrapping_add(bytes.size());
            }
            if self.ok() {
                // {DecodeSectionLength} enforces this with graceful error reporting.
                check_le!(total_length, max_module_size(), c"total_length <= max_module_size()");
            }
            rt::object!(mut all_bytes = UniqueArray::<u8>::new_for_overwrite(total_length));
            let mut ptr = all_bytes.begin();
            for bytes in rt::each(self.full_wire_bytes.begin_mut().__i, self.full_wire_bytes.end_mut().__i) {
                rt::memcpy(ptr.cast::<rt::c_void>(), bytes.data_mut().cast::<rt::c_void>(), bytes.size());
                ptr = ptr.add(bytes.size());
            }
            bytes_copy.assign_2(all_bytes.p());
        }
        // If we have a caching callback, then get the serialized module now via the
        // callback and try to deserialize it.
        if self.ok() && caching_callback.to_bool() {
            // Check that the embedder did call `set_has_compiled_module_bytes` before.
            if !self.has_compiled_module_bytes {
                fatal!(c"When passing a caching callback, you should have called SetHasCompiledModuleBytes before to avoid compilation during streaming");
            }
            let mut caching_interface = CachingInterface::new(self.p(), bytes_copy.p(), can_finish_synchronously);
            // Call the embedder.
            caching_callback.call(caching_interface.base.p());
            if caching_interface.did_deserialize {
                return;
            }
            // If we did not deserialize then `wire_bytes` still holds our owned copy.
            // The embedder did not provide a cached module or deserialization failed.
            // Restart decoding using |bytes_copy|.
            // Reset {full_wire_bytes} to a single empty vector.
            self.full_wire_bytes.assign(initializer_list::<vector<u8, allocator<u8>>>::of(
                &rt::scoped([vector::<u8, allocator<u8>>::new()]).0,
            ));
            self.m().has_compiled_module_bytes = false;
            self.on_bytes_received(vector_of_unique_array(bytes_copy.p()));
            // The decoder has received all wire bytes; fall through and finish.
        }
        // Update the stream state now to disallow further calls to {Finish} or
        // {Abort}.
        let _cmp = matches!(self.stream_state, StreamState::ReceivingBytes);
        rt::check!(_cmp, v8_fatal, c"StreamState::kReceivingBytes == stream_state_");
        self.m().stream_state = StreamState::Finished;
        if self.ok() && !self.state.dyn_is_finishing_allowed() {
            // The byte stream ended too early, we report an error.
            self.fail();
        }
        // Reset the processor field before calling {on_finished_stream} so any
        // subsequent {Abort} while the foreground completion task is pending is a
        // no-op.
        let failed = !self.ok();
        rt::scoped!(unique_ptr<StreamingProcessor, default_delete<StreamingProcessor>>, processor = unique_ptr::<StreamingProcessor, default_delete<StreamingProcessor>>::new_move(if failed { self.failed_processor.p() } else { self.processor.p() }));
        let a = processor.arrow();
        rt::object!(t = UniqueArray::<u8>::construct(bytes_copy.p()));
        a.on_finished_stream(t, failed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachingInterfaceVtable {
    pub get_wire_bytes: unsafe extern "C" fn(*const CachingInterface) -> rt::Words<u64, u64>,
    pub set_cached_compiled_module_bytes: unsafe extern "C" fn(*mut CachingInterface, rt::Words<u64, u64>) -> bool,
}

unsafe extern "C" fn caching_interface_vtable_get_wire_bytes(p0: *const CachingInterface) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).get_wire_bytes())
}

unsafe extern "C" fn caching_interface_vtable_set_cached_compiled_module_bytes(
    p0: *mut CachingInterface,
    p1: rt::Words<u64, u64>,
) -> bool {
    (*p0).set_cached_compiled_module_bytes(rt::same_bytes(p1))
}

pub static CACHING_INTERFACE_VTABLE: rt::Const<(rt::VTable<CachingInterfaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CachingInterfaceVtable {
        get_wire_bytes: caching_interface_vtable_get_wire_bytes,
        set_cached_compiled_module_bytes: caching_interface_vtable_set_cached_compiled_module_bytes,
    },
},));

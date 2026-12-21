// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-inl.h, src/ic/ic.cc, src/ic/ic.h
// What libv8.so has in another form than src/ic/ic.rs, or alone.

use super::*;

impl LoadIC {
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(&self, lookup: Ptr<LookupIterator>) {
        let handler: MaybeObjectHandle;
        if matches!(lookup.state(), LookupIteratorState::ACCESS_CHECK) {
            handler = MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
        } else if !lookup.is_found() {
            if lookup.is_any_private_name() {
                handler =
                    MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
            } else {
                handler = MaybeObjectHandle::with_object(LoadHandler::load_non_existent_with_lookup_start_object_map(
                    self.isolate(),
                    DirectHandle::from_handle(self.lookup_start_object_map()),
                ));
            }
        } else if self.is_load_global_ic() && matches!(lookup.state(), LookupIteratorState::JSPROXY) {
            // If there is proxy just install the slow stub since we need to call the
            // has_property trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::with_object(Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
        } else if matches!(lookup.state(), LookupIteratorState::MODULE_NAMESPACE) {
            return;
        } else {
            if self.is_load_global_ic() {
                lookup.try_lookup_cached_property();
                if matches!(lookup.state(), LookupIteratorState::DATA)
                    && lookup
                        .get_receiver()
                        .is_identical_to_direct_handle(lookup.get_holder::<Object, Handle<Object>>())
                {
                    // Now update the cell in the feedback vector.
                    self.nexus_mut().configure_property_cell_mode(lookup.get_property_cell());
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.name()));
                    return;
                }
                // Own DATA properties above are accessed directly via PropertyCell on the
                // JSGlobalObject and don't involve the JSGlobalProxy. For anything else
                // (e.g. prototype accessors), the handler would substitute global_proxy
                // as the receiver without performing an access check on it, and
                // LookupIterator didn't fail an access check because JSGlobalObject
                // belongs to the current (detached) native context while its global_proxy
                // may have been rebound to a new cross-origin context.
                if cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(lookup.get_receiver().deref()).is_detached()
                {
                    self.set_cache(lookup.get_name(), Handle::from_handle_smi(LoadHandler::load_slow(self.isolate())));
                    self.trace_ic(c"LoadGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
            }
            handler = self.compute_handler(lookup);
            check!(matches!(lookup.state(), LookupIteratorState::STRING_LOOKUP_START_OBJECT) || lookup.get_holder::<Object, Handle<Object>>().deref_object().eq(lookup.lookup_start_object().deref().base.base) || LoadHandler::can_handle_holder_not_lookup_start(handler.object().deref_object()), c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::MAX_INDEX.
        self.set_cache_maybe_object_handle(lookup.get_name(), handler.p());
        self.trace_ic(c"LoadIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
    }
}

impl StoreIC {
    /// Stub accessors.
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(
        &self,
        lookup: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
    ) {
        let handler: MaybeObjectHandle = if lookup.is_element()
            && !self.is_any_define_own()
            && is_js_object(lookup.get_receiver().deref().base)
            && may_have_typed_array_in_prototype_chain(
                self.isolate(),
                cast::<JSObject, JSAny, _, _>(lookup.get_receiver()),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            self.set_slow_stub_reason(c"typed array in the prototype chain".p());
            MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                self.isolate(),
                KeyedAccessStoreMode::InBounds,
            )))
        } else if self.lookup_for_write(lookup, value, store_origin) {
            if self.is_store_global_ic() {
                if matches!(lookup.state(), LookupIteratorState::DATA)
                    && lookup
                        .get_receiver()
                        .is_identical_to_direct_handle(lookup.get_holder::<Object, Handle<Object>>())
                {
                    // Now update the cell in the feedback vector.
                    self.nexus_mut().configure_property_cell_mode(lookup.get_property_cell());
                    self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
                // See comment in LoadIC::update_caches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if cast::<JSGlobalObject, JSAny, _, Tagged<JSGlobalObject>>(lookup.get_receiver().deref()).is_detached()
                {
                    self.set_slow_stub_reason(c"detached global object".p());
                    self.set_cache(
                        lookup.get_name(),
                        Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                            self.isolate(),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                    self.trace_ic(c"StoreGlobalIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
                    return;
                }
            }
            self.compute_handler(lookup)
        } else {
            self.set_slow_stub_reason(c"LookupForWrite said 'false'".p());
            MaybeObjectHandle::with_object(Handle::from_handle_smi(StoreHandler::store_slow_isolate(
                self.isolate(),
                KeyedAccessStoreMode::InBounds,
            )))
        };
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::MAX_INDEX.
        self.set_cache_maybe_object_handle(lookup.get_name(), handler.p());
        self.trace_ic(c"StoreIC".p(), DirectHandle::from_direct_handle_name(lookup.get_name()));
    }
}

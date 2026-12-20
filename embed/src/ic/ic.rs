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
    pub unsafe fn update_caches(this: *mut Self, lookup: *mut LookupIterator) {
        let handler: MaybeObjectHandle;
        if matches!(LookupIterator::state(lookup), LookupIteratorState::ACCESS_CHECK) {
            handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                IC::isolate(this as *const IC),
            )));
        } else if !LookupIterator::is_found(lookup) {
            if LookupIterator::is_any_private_name(lookup) {
                handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                    IC::isolate(this as *const IC),
                )));
            } else {
                handler = MaybeObjectHandle::with_object(LoadHandler::load_non_existent_with_lookup_start_object_map(
                    IC::isolate(this as *const IC),
                    DirectHandle::<Map>::from_handle(IC::lookup_start_object_map(this as *mut IC)),
                ));
            }
        } else if IC::is_load_global_ic(this as *const IC)
            && matches!(LookupIterator::state(lookup), LookupIteratorState::JSPROXY)
        {
            // If there is proxy just install the slow stub since we need to call the
            // has_property trap for global loads. The ProxyGetProperty builtin doesn't
            // handle this case.
            handler = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(
                IC::isolate(this as *const IC),
            )));
        } else if matches!(LookupIterator::state(lookup), LookupIteratorState::MODULE_NAMESPACE) {
            return;
        } else {
            if IC::is_load_global_ic(this as *const IC) {
                LookupIterator::try_lookup_cached_property(lookup);
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle::<Object>(LookupIterator::get_holder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::name(lookup)),
                    );
                    return;
                }
                // Own DATA properties above are accessed directly via PropertyCell on the
                // JSGlobalObject and don't involve the JSGlobalProxy. For anything else
                // (e.g. prototype accessors), the handler would substitute global_proxy
                // as the receiver without performing an access check on it, and
                // LookupIterator didn't fail an access check because JSGlobalObject
                // belongs to the current (detached) native context while its global_proxy
                // may have been rebound to a new cross-origin context.
                if JSGlobalObject::is_detached(
                    cast::<TaggedUnion<JSAny, TaggedObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSAny>(
                        LookupIterator::get_receiver(lookup).deref_2(),
                    )
                    .arrow(),
                ) {
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::<Object>::from_handle::<Smi>(LoadHandler::load_slow(IC::isolate(this as *const IC))),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"LoadGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            handler = Self::compute_handler(this, lookup);
            check!(matches!(LookupIterator::state(lookup), LookupIteratorState::STRING_LOOKUP_START_OBJECT) || LookupIterator::get_holder::<Object>(lookup).deref_object().base.eq(LookupIterator::lookup_start_object(lookup).deref_2().base.base) || LoadHandler::can_handle_holder_not_lookup_start(handler.object().deref_object()), c"lookup->state() == LookupIterator::STRING_LOOKUP_START_OBJECT || *lookup->GetHolder<Object>() == *(lookup->lookup_start_object()) || LoadHandler::CanHandleHolderNotLookupStart(*handler.object())");
        }
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::MAX_INDEX.
        IC::set_cache_maybe_object_handle(this as *mut IC, LookupIterator::get_name(lookup), &raw const handler);
        IC::trace_ic(
            this as *mut IC,
            c"LoadIC".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
        );
    }
}

impl StoreIC {
    /// Stub accessors.
    /// Update the inline cache and the global stub cache based on the
    /// lookup result.
    pub unsafe fn update_caches(
        this: *mut Self,
        lookup: *mut LookupIterator,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) {
        let handler: MaybeObjectHandle = if LookupIterator::is_element(lookup)
            && !IC::is_any_define_own(this as *const IC)
            && is_js_object(LookupIterator::get_receiver(lookup).deref_2().base)
            && may_have_typed_array_in_prototype_chain(
                IC::isolate(this as *const IC),
                cast::<DirectHandle<JSAny>, DirectHandle<JSObject>, JSObject, JSAny>(LookupIterator::get_receiver(
                    lookup,
                )),
            ) {
            // Make sure we don't handle this in IC if there's any JSTypedArray in
            // the {receiver}'s prototype chain, since that prototype is going to
            // swallow all stores that are out-of-bounds for said prototype, and we
            // just let the runtime deal with the complexity of this.
            IC::set_slow_stub_reason(this as *mut IC, c"typed array in the prototype chain".as_ptr());
            MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                KeyedAccessStoreMode::InBounds,
            )))
        } else if Self::lookup_for_write(this, lookup, value, store_origin) {
            if IC::is_store_global_ic(this as *const IC) {
                if matches!(LookupIterator::state(lookup), LookupIteratorState::DATA)
                    && LookupIterator::get_receiver(lookup)
                        .is_identical_to_direct_handle::<Object>(LookupIterator::get_holder::<Object>(lookup))
                {
                    // Now update the cell in the feedback vector.
                    FeedbackNexus::configure_property_cell_mode(
                        IC::nexus_mut(this as *mut IC),
                        LookupIterator::get_property_cell(lookup),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
                // See comment in LoadIC::update_caches: own DATA properties above use
                // PropertyCell on the JSGlobalObject directly, whereas other handlers
                // (e.g. prototype accessors) substitute global_proxy as the receiver,
                // which may have been rebound to a cross-origin context upon detachment.
                if JSGlobalObject::is_detached(
                    cast::<TaggedUnion<JSAny, TaggedObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSAny>(
                        LookupIterator::get_receiver(lookup).deref_2(),
                    )
                    .arrow(),
                ) {
                    IC::set_slow_stub_reason(this as *mut IC, c"detached global object".as_ptr());
                    IC::set_cache(
                        this as *mut IC,
                        LookupIterator::get_name(lookup),
                        Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                            IC::isolate(this as *const IC),
                            KeyedAccessStoreMode::InBounds,
                        )),
                    );
                    IC::trace_ic(
                        this as *mut IC,
                        c"StoreGlobalIC".as_ptr(),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
                    );
                    return;
                }
            }
            Self::compute_handler(this, lookup)
        } else {
            IC::set_slow_stub_reason(this as *mut IC, c"LookupForWrite said 'false'".as_ptr());
            MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<Smi>(StoreHandler::store_slow_isolate(
                IC::isolate(this as *const IC),
                KeyedAccessStoreMode::InBounds,
            )))
        };
        // Can't use {lookup->name()} because the LookupIterator might be in
        // "elements" mode for keys that are strings representing integers above
        // JSArray::MAX_INDEX.
        IC::set_cache_maybe_object_handle(this as *mut IC, LookupIterator::get_name(lookup), &raw const handler);
        IC::trace_ic(
            this as *mut IC,
            c"StoreIC".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(lookup)),
        );
    }
}

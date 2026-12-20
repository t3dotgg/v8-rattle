// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-scopes-inl.h, src/objects/allocation-site-scopes.h

use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::utils::print_f;

/// AllocationSiteContext is the base class for walking and copying a nested
/// boilerplate with AllocationSite tracking support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteContext {
    pub isolate: *mut Isolate,
    pub top: Handle<AllocationSite>,
    pub current: Handle<AllocationSite>,
}

impl AllocationSiteContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate: std::ptr::null_mut::<Isolate>(),
            top: Handle::<AllocationSite>::new(),
            current: Handle::<AllocationSite>::new(),
        };
        this.isolate = isolate;
        this
    }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> DirectHandle<AllocationSite> {
        DirectHandle::<AllocationSite>::from_handle((*this).top)
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> DirectHandle<AllocationSite> {
        DirectHandle::<AllocationSite>::from_handle((*this).current)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn update_current_site(this: *mut Self, site: Tagged<AllocationSite>) {
        Handle::<AllocationSite>::patch_value(&raw mut (*this).current, site);
    }
}

/// AllocationSiteUsageContext aids in tracking AllocationSites for components of
/// a copied object literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteUsageContext {
    pub base: AllocationSiteContext,
    pub top_site: Handle<AllocationSite>,
    pub activated: bool,
}

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, site: Handle<AllocationSite>, activated: bool) -> Self {
        Self { base: AllocationSiteContext::new(isolate), top_site: site, activated }
    }

    pub const COPYING: bool = true;
}

impl AllocationSiteContext {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn initialize_traversal(this: *mut Self, site: Handle<AllocationSite>) {
        (*this).top = site;
        // {current} is updated in place to not create unnecessary Handles, hence
        // we initially need a separate handle.
        (*this).current = Handle::<AllocationSite>::make((*this).top.deref(), Self::isolate(this));
    }
}

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn enter_new_scope(this: *mut Self) -> Handle<AllocationSite> {
        if AllocationSiteContext::top(this as *mut AllocationSiteContext).is_null() {
            AllocationSiteContext::initialize_traversal(this as *mut AllocationSiteContext, (*this).top_site);
        } else {
            // Advance current site
            let nested_site = AllocationSite::nested_site(
                AllocationSiteContext::current(this as *mut AllocationSiteContext).arrow().arrow().arrow(),
            )
            .base;
            // Something is wrong if we advance to the end of the list here.
            AllocationSiteContext::update_current_site(
                this as *mut AllocationSiteContext,
                cast::<TaggedObject, Tagged<AllocationSite>, AllocationSite, Object>(nested_site),
            );
        }
        Handle::with_object(
            AllocationSiteContext::current(this as *mut AllocationSiteContext).deref(),
            AllocationSiteContext::isolate(this as *mut AllocationSiteContext),
        )
    }

    #[inline]
    pub unsafe fn should_track_allocation_site(this: *mut Self, object: DirectHandle<JSObject>) -> bool {
        if (*this).activated
            && AllocationSite::can_track(Map::instance_type(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ))
        {
            if AllocationSite::should_track(JSObject::get_elements_kind(object.arrow().arrow().arrow())) {
                if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_bool() {
                    print_f(
                        c"*** Tracking AllocationSite for JSArray %p\n".as_ptr(),
                        rt::va!(HeapObject::ptr(object.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void),
                    );
                }
                return true;
            }
        }
        false
    }
}

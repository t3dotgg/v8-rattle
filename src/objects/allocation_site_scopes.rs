// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-scopes-inl.h, src/objects/allocation-site-scopes.h

use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

/// AllocationSiteContext is the base class for walking and copying a nested
/// boilerplate with AllocationSite tracking support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteContext {
    pub isolate: Ptr<Isolate>,
    pub top: Handle_2<AllocationSite>,
    pub current: Handle_2<AllocationSite>,
}

impl AllocationSiteContext {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { isolate: Ptr::null(), top: Handle_2::new(), current: Handle_2::new() };
        this.isolate = isolate;
        this
    }

    #[inline]
    pub unsafe fn top(&self) -> DirectHandle<AllocationSite> { DirectHandle::from_handle(self.top) }

    #[inline]
    pub unsafe fn current(&self) -> DirectHandle<AllocationSite> { DirectHandle::from_handle(self.current) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn update_current_site(&self, site: Tagged<AllocationSite>) { self.current.patch_value(site); }
}

/// AllocationSiteUsageContext aids in tracking AllocationSites for components of
/// a copied object literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteUsageContext {
    pub base: AllocationSiteContext,
    pub top_site: Handle_2<AllocationSite>,
    pub activated: bool,
}

rt::derives!(AllocationSiteUsageContext, base: AllocationSiteContext);

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, site: Handle_2<AllocationSite>, activated: bool) -> Self {
        Self { base: AllocationSiteContext::new(isolate), top_site: site, activated }
    }

    pub const COPYING: bool = true;
}

impl AllocationSiteContext {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn initialize_traversal(&self, site: Handle_2<AllocationSite>) {
        self.m().top = site;
        // {current} is updated in place to not create unnecessary Handles, hence
        // we initially need a separate handle.
        self.m().current = Handle_2::make(self.top.deref(), self.isolate());
    }
}

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn enter_new_scope(&self) -> Handle_2<AllocationSite> {
        if self.top().is_null() {
            self.initialize_traversal(self.top_site);
        } else {
            // Advance current site
            let nested_site = self.current().nested_site().base;
            // Something is wrong if we advance to the end of the list here.
            self.update_current_site(cast::<AllocationSite, Object, _, _>(nested_site));
        }
        Handle_2::with_object(self.current().deref(), self.isolate())
    }

    #[inline]
    pub unsafe fn should_track_allocation_site(&self, object: DirectHandle<JSObject>) -> bool {
        if self.activated && AllocationSite::can_track(object.map().instance_type()) {
            if AllocationSite::should_track(object.get_elements_kind()) {
                if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_value() {
                    printf(
                        c"*** Tracking AllocationSite for JSArray %p\n".p(),
                        rt::va!(Ptr::new(object.ptr() as *mut rt::c_void)),
                    );
                }
                return true;
            }
        }
        false
    }
}

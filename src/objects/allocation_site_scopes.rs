// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-scopes-inl.h, src/objects/allocation-site-scopes.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::utils::PrintF;

impl AllocationSiteContext {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn InitializeTraversal(this: *mut Self, site: Handle<AllocationSite>) {
        (*this).top_ = site;
        // {current_} is updated in place to not create unnecessary Handles, hence
        // we initially need a separate handle.
        (*this).current_ =
            Handle::<AllocationSite>::New((*this).top_.internal_op_deref_const_a21ff(), Self::isolate(this));
    }
}

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn EnterNewScope(this: *mut Self) -> Handle<AllocationSite> {
        if AllocationSiteContext::top(this as *mut AllocationSiteContext).is_null() {
            AllocationSiteContext::InitializeTraversal(this as *mut AllocationSiteContext, (*this).top_site_);
        } else {
            // Advance current site
            let nested_site = AllocationSite::nested_site(
                AllocationSiteContext::current(this as *mut AllocationSiteContext)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            )
            .base;
            // Something is wrong if we advance to the end of the list here.
            AllocationSiteContext::update_current_site(
                this as *mut AllocationSiteContext,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AllocationSite>(
                    nested_site,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        Handle::<AllocationSite>::internal_new_T_Isolate_ptr_8d6f3(
            AllocationSiteContext::current(this as *mut AllocationSiteContext).internal_op_deref_const_6bcd5(),
            AllocationSiteContext::isolate(this as *mut AllocationSiteContext),
        )
    }

    #[inline]
    pub unsafe fn ShouldTrackAllocationSite(this: *mut Self, object: DirectHandle<JSObject>) -> bool {
        if (*this).activated_
            && AllocationSite::CanTrack(Map::instance_type(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ))
        {
            if AllocationSite::ShouldTrack(JSObject::GetElementsKind(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )) {
                if FlagValues::trace_creation_allocation_sites.to_bool() {
                    PrintF(
                        c"*** Tracking AllocationSite for JSArray %p\n".as_ptr(),
                        rt::va!(HeapObject::ptr(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void),
                    );
                }
                return true;
            }
        }
        false
    }
}

/// AllocationSiteContext is the base class for walking and copying a nested
/// boilerplate with AllocationSite tracking support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteContext {
    pub isolate_: *mut Isolate,
    pub top_: Handle<AllocationSite>,
    pub current_: Handle<AllocationSite>,
}

impl AllocationSiteContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate_: std::ptr::null_mut::<Isolate>(),
            top_: Handle::<AllocationSite>::new(),
            current_: Handle::<AllocationSite>::new(),
        };
        this.isolate_ = isolate;
        this
    }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> DirectHandle<AllocationSite> {
        DirectHandle::<AllocationSite>::internal_new_T_674_f08ef((*this).top_)
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> DirectHandle<AllocationSite> {
        DirectHandle::<AllocationSite>::internal_new_T_674_f08ef((*this).current_)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn update_current_site(this: *mut Self, site: internal_Tagged_c3d49<AllocationSite, Tagged_HeapObject>) {
        Handle::<AllocationSite>::PatchValue(&raw mut (*this).current_, site);
    }
}

/// AllocationSiteUsageContext aids in tracking AllocationSites for components of
/// a copied object literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteUsageContext {
    pub base: AllocationSiteContext,
    pub top_site_: Handle<AllocationSite>,
    pub activated_: bool,
}

impl AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, site: Handle<AllocationSite>, activated: bool) -> Self {
        Self { base: AllocationSiteContext::new(isolate), top_site_: site, activated_: activated }
    }

    pub const kCopying: bool = true;
}

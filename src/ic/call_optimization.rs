// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/call-optimization.cc, src/ic/call-optimization.h

use crate::lib::optional::optional;
use crate::src::base::address_region::New;
use crate::src::execution::isolate::ForSandbox;
use crate::src::handles::handles::{DirectHandle, DirectHandle_2, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, is_function_template_info, is_js_function, is_js_object};
use crate::src::objects::instance_type::{is_js_global_proxy_map, is_js_object_map};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{is_null, is_null_object, is_undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;

/// Holds information about possible function call optimizations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOptimization {
    pub constant_function: Handle<JSFunction>,
    pub expected_receiver_type: Handle<FunctionTemplateInfo>,
    pub api_call_info: Handle<FunctionTemplateInfo>,
    /// TODO(gsathya): Change these to be a bitfield and do a single fast check
    /// rather than two checks.
    pub is_simple_api_call: bool,
    pub accept_any_receiver: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HolderLookup {
    HolderNotFound,
    HolderIsReceiver,
    HolderFound,
}

impl CallOptimization {
    #[inline]
    pub unsafe fn is_constant_call(this: *const Self) -> bool { !(*this).constant_function.base.is_null() }

    #[inline]
    pub unsafe fn accept_any_receiver(this: *const Self) -> bool { (*this).accept_any_receiver }

    #[inline]
    pub unsafe fn requires_signature_check(this: *const Self) -> bool { !(*this).expected_receiver_type.base.is_null() }

    #[inline]
    pub unsafe fn is_simple_api_call(this: *const Self) -> bool { (*this).is_simple_api_call }

    #[inline]
    pub unsafe fn api_call_info(this: *const Self) -> DirectHandle<FunctionTemplateInfo> {
        DirectHandle::<FunctionTemplateInfo>::from_handle((*this).api_call_info)
    }

    pub unsafe fn construct<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT, function: Handle<Object>)
    where
        IsolateT: ForSandbox,
        Handle<FunctionTemplateInfo>: New<Tagged<FunctionTemplateInfo>, *mut IsolateT>,
        Tagged<FunctionTemplateInfo>: Handle_2<IsolateT, FunctionTemplateInfo>,
    {
        (*this).constant_function = Handle::<JSFunction>::new();
        (*this).expected_receiver_type = Handle::<FunctionTemplateInfo>::new();
        (*this).api_call_info = Handle::<FunctionTemplateInfo>::new();
        (*this).is_simple_api_call = false;
        (*this).accept_any_receiver = false;
        if is_js_function(function.deref_object()) {
            Self::initialize_js_function::<IsolateT>(
                this,
                isolate,
                cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(function),
            );
        } else if is_function_template_info(function.deref_object()) {
            Self::initialize::<IsolateT>(
                this,
                isolate,
                cast::<Handle<Object>, Handle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(function),
            );
        }
    }

    pub unsafe fn lookup_holder_of_expected_type<IsolateT: Copy>(
        this: *const Self,
        isolate: *mut IsolateT,
        mut object_map: DirectHandle<Map>,
        holder_lookup: *mut HolderLookup,
    ) -> Handle<JSObject>
    where
        Handle<JSObject>: New<Tagged<JSObject>, *mut IsolateT>,
        Tagged<Map>: DirectHandle_2<IsolateT, Map>,
    {
        if !is_js_object_map(object_map.deref()) {
            *holder_lookup = HolderLookup::HolderNotFound;
            return Handle::null();
        }
        if (*this).expected_receiver_type.base.is_null()
            || FunctionTemplateInfo::is_template_for_map(
                (*this).expected_receiver_type.arrow().arrow(),
                object_map.deref(),
            )
        {
            *holder_lookup = HolderLookup::HolderIsReceiver;
            return Handle::null();
        }
        if is_js_global_proxy_map(object_map.deref())
            && !is_null(Map::prototype(object_map.arrow().arrow().arrow()).base)
        {
            let raw_prototype = cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(
                Map::prototype(object_map.arrow().arrow().arrow()),
            );
            let prototype = <Handle<JSObject> as New<Tagged<JSObject>, *mut IsolateT>>::new(raw_prototype, isolate);
            object_map = <Tagged<Map> as DirectHandle_2<IsolateT, Map>>::direct_handle(
                HeapObject::map(prototype.arrow().arrow() as *const HeapObject),
                isolate,
            );
            if FunctionTemplateInfo::is_template_for_map(
                (*this).expected_receiver_type.arrow().arrow(),
                object_map.deref(),
            ) {
                *holder_lookup = HolderLookup::HolderFound;
                return prototype;
            }
        }
        *holder_lookup = HolderLookup::HolderNotFound;
        Handle::null()
    }

    pub unsafe fn initialize<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        function_template_info: Handle<FunctionTemplateInfo>,
    ) where
        Tagged<FunctionTemplateInfo>: Handle_2<IsolateT, FunctionTemplateInfo>,
    {
        if !FunctionTemplateInfo::has_callback::<IsolateT>(function_template_info.arrow().arrow(), isolate) {
            return;
        }
        (*this).api_call_info = function_template_info;
        let signature = FunctionTemplateInfo::signature(function_template_info.arrow().arrow()).base;
        if !is_undefined(signature) {
            (*this).expected_receiver_type =
                <Tagged<FunctionTemplateInfo> as Handle_2<IsolateT, FunctionTemplateInfo>>::handle(
                    cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(signature),
                    isolate,
                );
        }
        (*this).is_simple_api_call = true;
        (*this).accept_any_receiver = FunctionTemplateInfo::accept_any_receiver(function_template_info.arrow().arrow());
    }

    pub unsafe fn initialize_js_function<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        function: Handle<JSFunction>,
    ) where
        IsolateT: ForSandbox,
        Handle<FunctionTemplateInfo>: New<Tagged<FunctionTemplateInfo>, *mut IsolateT>,
        Tagged<FunctionTemplateInfo>: Handle_2<IsolateT, FunctionTemplateInfo>,
    {
        if function.base.is_null()
            || !JSFunction::is_compiled(function.arrow().arrow(), IsolateForSandbox::new::<IsolateT>(isolate))
        {
            return;
        }
        (*this).constant_function = function;
        Self::analyze_possible_api_function::<IsolateT>(
            this,
            isolate,
            DirectHandle::<JSFunction>::from_handle(function),
        );
    }

    /// Determines whether the given function can be called using the
    /// fast api call builtin.
    pub unsafe fn analyze_possible_api_function<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        function: DirectHandle<JSFunction>,
    ) where
        Handle<FunctionTemplateInfo>: New<Tagged<FunctionTemplateInfo>, *mut IsolateT>,
        Tagged<FunctionTemplateInfo>: Handle_2<IsolateT, FunctionTemplateInfo>,
    {
        if !SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            return;
        }
        let function_template_info =
            <Handle<FunctionTemplateInfo> as New<Tagged<FunctionTemplateInfo>, *mut IsolateT>>::new(
                SharedFunctionInfo::api_func_data(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
                isolate,
            );
        Self::initialize::<IsolateT>(this, isolate, function_template_info);
    }

    /// Gets accessor context by given holder map via holder's constructor.
    /// If the holder is a remote object returns empty optional.
    /// This method must not be called for holder maps with null constructor
    /// because they can't be holders for lazy accessor pairs anyway.
    pub unsafe fn get_accessor_context(this: *const Self, holder_map: Tagged<Map>) -> optional<Tagged<NativeContext>> {
        if Self::is_constant_call(this) {
            return optional::from_v(JSFunction::native_context((*this).constant_function.arrow().arrow()));
        }
        let maybe_native_context =
            Map::native_context_or_null(HeapObject::map(holder_map.arrow() as *const HeapObject).arrow());
        if is_null_object(maybe_native_context) {
            // The holder is a remote object which doesn't have a creation context.
            return optional::new();
        }
        optional::from_v(cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(maybe_native_context))
    }

    /// Return true if the accessor context for given holder doesn't match
    /// given native context of if the holder is a remote object.
    pub unsafe fn is_cross_context_lazy_accessor_pair(
        this: *const Self,
        native_context: Tagged<NativeContext>,
        holder_map: Tagged<Map>,
    ) -> bool {
        if Self::is_constant_call(this) {
            return false;
        }
        let mut maybe_context = Self::get_accessor_context(this, holder_map);
        if !maybe_context.base.base.base.base.base.has_value() {
            // The holder is a remote object which doesn't have a creation context.
            return true;
        }
        native_context.base.base.ne((*optional::<Tagged<NativeContext>>::value_mut(&raw mut maybe_context)).base.base)
    }

    pub unsafe fn is_compatible_receiver_map(
        this: *const Self,
        api_holder: DirectHandle<JSObject>,
        holder: Handle<JSObject>,
        holder_lookup: HolderLookup,
    ) -> bool {
        match holder_lookup {
            HolderLookup::HolderNotFound => false,
            HolderLookup::HolderIsReceiver => true,
            HolderLookup::HolderFound => {
                if api_holder.is_identical_to::<JSObject>(holder) {
                    return true;
                }
                // Check if holder is in prototype chain of api_holder.
                let mut object = api_holder.deref();
                loop {
                    let prototype = TaggedObject::from_tagged_impl(
                        Map::prototype(HeapObject::map(object.arrow() as *const HeapObject).arrow()).base.base,
                    );
                    if !is_js_object(prototype) {
                        return false;
                    }
                    if prototype.base.eq(holder.deref().base.base) {
                        return true;
                    }
                    object = cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(prototype);
                }
            }
        }
    }
}

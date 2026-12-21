// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/call-optimization.cc, src/ic/call-optimization.h

use crate::lib::optional::optional_3;
use crate::src::base::small_vector::NewWithObject;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::factory_base;
use crate::src::heap::factory_base::{DirectHandleAbstractCode, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, is_function_template_info, is_js_function, is_js_object};
use crate::src::objects::instance_type::{is_js_global_proxy_map, is_js_object_map};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_null, is_null_object, is_undefined};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::JSPrototype;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_native_context, src::objects::heap_object::is_native_context_heap_object};

/// Holds information about possible function call optimizations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOptimization {
    pub constant_function: Handle_2<JSFunction>,
    pub expected_receiver_type: Handle_2<FunctionTemplateInfo>,
    pub api_call_info: Handle_2<FunctionTemplateInfo>,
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
    pub unsafe fn is_constant_call(&self) -> bool { !self.constant_function.base.is_null() }

    #[inline]
    pub unsafe fn accept_any_receiver(&self) -> bool { self.accept_any_receiver }

    #[inline]
    pub unsafe fn requires_signature_check(&self) -> bool { !self.expected_receiver_type.base.is_null() }

    #[inline]
    pub unsafe fn is_simple_api_call(&self) -> bool { self.is_simple_api_call }

    #[inline]
    // DCHECK(is_simple_api_call());
    pub unsafe fn api_call_info(&self) -> DirectHandle<FunctionTemplateInfo> {
        DirectHandle::from_handle(self.api_call_info)
    }

    pub unsafe fn construct<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>, function: Handle<Object>)
    where
        IsolateForSandbox: New<IsolateT>,
        Handle_2<FunctionTemplateInfo>: NewWithObject<Tagged<FunctionTemplateInfo>, Ptr<IsolateT>>,
        Tagged<FunctionTemplateInfo>:
            factory_base::Handle<IsolateT, Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>,
    {
        self.m().constant_function = Handle_2::<JSFunction>::new();
        self.m().expected_receiver_type = Handle_2::<FunctionTemplateInfo>::new();
        self.m().api_call_info = Handle_2::<FunctionTemplateInfo>::new();
        self.m().is_simple_api_call = false;
        self.m().accept_any_receiver = false;
        if is_js_function(function.deref_object()) {
            self.initialize_js_function(isolate, cast::<JSFunction, Object, _, _>(function));
        } else if is_function_template_info(function.deref_object()) {
            self.initialize(isolate, cast::<FunctionTemplateInfo, Object, _, _>(function));
        }
    }

    pub unsafe fn lookup_holder_of_expected_type<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        mut object_map: DirectHandle<Map>,
        holder_lookup: Ptr<HolderLookup>,
    ) -> Handle_2<JSObject>
    where
        Handle_2<JSObject>: NewWithObject<Tagged<JSObject>, Ptr<IsolateT>>,
        Tagged<Map>: DirectHandleAbstractCode<IsolateT, Map, Handle_2<Map>>,
    {
        // DCHECK(is_simple_api_call());
        if !is_js_object_map(object_map.deref()) {
            *holder_lookup.m() = HolderLookup::HolderNotFound;
            return Handle_2::null();
        }
        if self.expected_receiver_type.base.is_null()
            || self.expected_receiver_type.is_template_for_map(object_map.deref())
        {
            *holder_lookup.m() = HolderLookup::HolderIsReceiver;
            return Handle_2::null();
        }
        if is_js_global_proxy_map(object_map.deref()) && !is_null(object_map.prototype().base) {
            let raw_prototype = cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(object_map.prototype());
            let prototype =
                <Handle_2<JSObject> as NewWithObject<Tagged<JSObject>, Ptr<IsolateT>>>::new(raw_prototype, isolate);
            object_map = <Tagged<Map> as DirectHandleAbstractCode<IsolateT, Map, Handle_2<Map>>>::direct_handle(
                prototype.map(),
                isolate,
            );
            if self.expected_receiver_type.is_template_for_map(object_map.deref()) {
                *holder_lookup.m() = HolderLookup::HolderFound;
                return prototype;
            }
        }
        *holder_lookup.m() = HolderLookup::HolderNotFound;
        Handle_2::null()
    }

    pub unsafe fn initialize<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        function_template_info: Handle_2<FunctionTemplateInfo>,
    ) where
        Tagged<FunctionTemplateInfo>:
            factory_base::Handle<IsolateT, Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>,
    {
        if !function_template_info.has_callback(isolate) {
            return;
        }
        self.m().api_call_info = function_template_info;
        let signature = function_template_info.signature().base;
        if !is_undefined(signature) {
            self.m().expected_receiver_type = <Tagged<FunctionTemplateInfo> as factory_base::Handle<
                IsolateT,
                Handle_2<FunctionTemplateInfo>,
                FunctionTemplateInfo,
            >>::handle(
                cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(signature),
                isolate,
            );
        }
        self.m().is_simple_api_call = true;
        self.m().accept_any_receiver = function_template_info.accept_any_receiver();
    }

    pub unsafe fn initialize_js_function<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>, function: Handle_2<JSFunction>)
    where
        IsolateForSandbox: New<IsolateT>,
        Handle_2<FunctionTemplateInfo>: NewWithObject<Tagged<FunctionTemplateInfo>, Ptr<IsolateT>>,
        Tagged<FunctionTemplateInfo>:
            factory_base::Handle<IsolateT, Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>,
    {
        if function.base.is_null() || !function.is_compiled(<IsolateForSandbox as New<IsolateT>>::new(isolate)) {
            return;
        }
        self.m().constant_function = function;
        self.analyze_possible_api_function(isolate, DirectHandle::from_handle(function));
    }

    /// Determines whether the given function can be called using the
    /// fast api call builtin.
    pub unsafe fn analyze_possible_api_function<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        function: DirectHandle<JSFunction>,
    ) where
        Handle_2<FunctionTemplateInfo>: NewWithObject<Tagged<FunctionTemplateInfo>, Ptr<IsolateT>>,
        Tagged<FunctionTemplateInfo>:
            factory_base::Handle<IsolateT, Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>,
    {
        if !function.shared().is_api_function() {
            return;
        }
        let function_template_info = <Handle_2<FunctionTemplateInfo> as NewWithObject<
            Tagged<FunctionTemplateInfo>,
            Ptr<IsolateT>,
        >>::new(function.shared().api_func_data(), isolate);
        self.initialize(isolate, function_template_info);
    }

    /// Gets accessor context by given holder map via holder's constructor.
    /// If the holder is a remote object returns empty optional.
    /// This method must not be called for holder maps with null constructor
    /// because they can't be holders for lazy accessor pairs anyway.
    pub unsafe fn get_accessor_context(&self, holder_map: Tagged<Map>) -> optional_3<Tagged<NativeContext>> {
        if self.is_constant_call() {
            return optional_3::from_value(self.constant_function.native_context());
        }
        let maybe_native_context = holder_map.map().native_context_or_null();
        if is_null_object(maybe_native_context) {
            // The holder is a remote object which doesn't have a creation context.
            return optional_3::new();
        }
        rt::dcheck!(is_native_context(maybe_native_context));
        optional_3::from_value(cast::<NativeContext, Object, _, Tagged<NativeContext>>(maybe_native_context))
    }

    /// Return true if the accessor context for given holder doesn't match
    /// given native context of if the holder is a remote object.
    pub unsafe fn is_cross_context_lazy_accessor_pair(
        &self,
        native_context: Tagged<NativeContext>,
        holder_map: Tagged<Map>,
    ) -> bool {
        rt::dcheck!(is_native_context_heap_object(native_context.base));
        if self.is_constant_call() {
            return false;
        }
        let maybe_context = self.get_accessor_context(holder_map);
        if !maybe_context.base.base.base.base.base.has_value() {
            // The holder is a remote object which doesn't have a creation context.
            return true;
        }
        native_context.base.base.ne(maybe_context.value_mut().base.base)
    }

    pub unsafe fn is_compatible_receiver_map(
        &self,
        api_holder: DirectHandle<JSObject>,
        holder: Handle_2<JSObject>,
        holder_lookup: HolderLookup,
    ) -> bool {
        rt::dcheck!(self.is_simple_api_call());
        match holder_lookup {
            HolderLookup::HolderNotFound => false,
            HolderLookup::HolderIsReceiver => true,
            HolderLookup::HolderFound => {
                if api_holder.is_identical_to(holder) {
                    return true;
                }
                // Check if holder is in prototype chain of api_holder.
                let mut object = api_holder.deref();
                loop {
                    let prototype = TaggedObject::from_tagged_impl(object.map().prototype().base.base);
                    if !is_js_object(prototype) {
                        return false;
                    }
                    if prototype.eq(holder.deref().base.base) {
                        return true;
                    }
                    object = cast::<JSObject, Object, _, Tagged<JSObject>>(prototype);
                }
            }
        }
    }
}

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-property-iterator.cc, src/debug/debug-property-iterator.h

use std::ptr;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just, just_4, nothing};
use crate::include::v8_object::PropertyAttribute;
use crate::include::v8_primitive::Name;
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::common::globals::WhereToStart;
use crate::src::debug::debug_interface::{NativeAccessorType, PropertyDescriptor, PropertyIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::objects::{name, property_descriptor};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{
    is_accessor_info, is_js_deferred_module_namespace_heap_object, is_js_proxy_heap_object,
    is_js_typed_array_heap_object,
};
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::module::{JSDeferredModuleNamespace, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{ALL_PROPERTIES, ENUMERABLE_STRINGS, PropertyFilter};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIterator {
    pub base: PropertyIterator,
    pub isolate: Ptr<Isolate>,
    pub prototype_iterator: PrototypeIterator,
    pub stage: DebugPropertyIteratorEnum,
    pub skip_indices: bool,
    pub current_key_index: usize,
    pub current_keys: Handle_2<FixedArray>,
    pub current_keys_length: usize,
    pub calculated_native_accessor_flags: bool,
    pub native_accessor_flags: i32,
    pub is_own: bool,
    pub is_done: bool,
}

rt::derives!(DebugPropertyIterator, base: PropertyIterator);

pub type DebugPropertyIteratorEnum = u32;
impl DebugPropertyIterator {
    pub const EXOTIC_INDICES: DebugPropertyIteratorEnum = 0;
    pub const ENUMERABLE_STRINGS: DebugPropertyIteratorEnum = 1;
    pub const ALL_PROPERTIES: DebugPropertyIteratorEnum = 2;

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DebugPropertyIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PropertyIterator::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIterator),
    pub delete: unsafe fn(*mut DebugPropertyIterator),
    pub done: unsafe fn(*const DebugPropertyIterator) -> bool,
    pub advance: unsafe fn(*mut DebugPropertyIterator) -> Maybe<bool>,
    pub name: unsafe fn(*const DebugPropertyIterator) -> Local<Name>,
    pub is_native_accessor: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut DebugPropertyIterator) -> Maybe<u32>,
    pub descriptor: unsafe fn(*mut DebugPropertyIterator) -> Maybe<PropertyDescriptor>,
    pub is_own: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub is_array_index: unsafe fn(*mut DebugPropertyIterator) -> bool,
}

pub static DEBUG_PROPERTY_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugPropertyIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugPropertyIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            done: |p0| unsafe { (*p0).done() },
            advance: |p0| unsafe { (*p0).advance() },
            name: |p0| unsafe { (*p0).name() },
            is_native_accessor: |p0| unsafe { (*p0).is_native_accessor() },
            has_native_getter: |p0| unsafe { (*p0).has_native_getter() },
            has_native_setter: |p0| unsafe { (*p0).has_native_setter() },
            attributes: |p0| unsafe { (*p0).attributes() },
            descriptor: |p0| unsafe { (*p0).descriptor() },
            is_own: |p0| unsafe { (*p0).is_own() },
            is_array_index: |p0| unsafe { (*p0).is_array_index() },
        },
    },));

impl DebugPropertyIterator {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        skip_indices: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Can't use std::make_unique as Ctor is private.
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(isolate, receiver, skip_indices);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, iterator = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        if is_js_proxy_heap_object(receiver.deref().base) {
            iterator.advance_to_prototype();
        }
        if !iterator.fill_keys_for_current_prototype_and_stage() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if iterator.should_move_to_next_stage() && !iterator.advance_internal() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(iterator.p())
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, receiver: DirectHandle<JSReceiver>, skip_indices: bool) {
        *self.p().cast::<PropertyIterator>().m() = PropertyIterator::new();
        self.m().vptr = Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_VTABLE));
        self.m().isolate = isolate;
        self.prototype_iterator.construct(isolate, receiver, WhereToStart::StartAtReceiver, WhereToEnd::END_AT_NULL);
        self.m().stage = Self::EXOTIC_INDICES;
        self.m().skip_indices = skip_indices;
        self.m().current_key_index = 0;
        self.m().current_keys = self.isolate.factory().empty_fixed_array();
        self.m().current_keys_length = 0;
        self.m().calculated_native_accessor_flags = false;
        self.m().native_accessor_flags = 0;
        self.m().is_own = true;
        self.m().is_done = false;
    }

    pub unsafe fn done(&self) -> bool { self.is_done }

    pub unsafe fn advance_to_prototype(&self) {
        self.m().stage = Self::EXOTIC_INDICES;
        self.m().is_own = false;
        if !self.prototype_iterator.has_access() {
            self.m().is_done = true;
        }
        self.prototype_iterator.advance_ignoring_proxies();
        while !self.prototype_iterator.is_at_end()
            && is_js_proxy_heap_object(
                PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(
                    self.prototype_iterator.p(),
                )
                .deref()
                .base,
            )
        {
            self.prototype_iterator.advance_ignoring_proxies();
        }
        if self.prototype_iterator.is_at_end() {
            self.m().is_done = true;
        }
    }

    pub unsafe fn advance_internal(&self) -> bool {
        self.m().current_key_index = self.current_key_index.wrapping_add(1);
        self.m().calculated_native_accessor_flags = false;
        while self.should_move_to_next_stage() {
            match self.stage {
                Self::EXOTIC_INDICES => {
                    self.m().stage = Self::ENUMERABLE_STRINGS;
                }
                Self::ENUMERABLE_STRINGS => {
                    self.m().stage = Self::ALL_PROPERTIES;
                }
                Self::ALL_PROPERTIES => {
                    self.advance_to_prototype();
                }
                _ => {}
            }
            if !self.fill_keys_for_current_prototype_and_stage() {
                return false;
            }
        }
        true
    }

    pub unsafe fn is_native_accessor(&self) -> bool {
        self.calculate_native_accessor_flags();
        self.native_accessor_flags != 0
    }

    pub unsafe fn has_native_getter(&self) -> bool {
        self.calculate_native_accessor_flags();
        (self.native_accessor_flags & NativeAccessorType::HasGetter as i32) != 0
    }

    pub unsafe fn has_native_setter(&self) -> bool {
        self.calculate_native_accessor_flags();
        (self.native_accessor_flags & NativeAccessorType::HasSetter as i32) != 0
    }

    pub unsafe fn raw_name(&self) -> DirectHandle<name::Name> {
        rt::dcheck!(!self.done());
        if self.stage == Self::EXOTIC_INDICES {
            <DirectHandle<name::Name>>::from_handle_string(
                self.isolate.factory().size_to_string(self.current_key_index, true),
            )
        } else {
            cast::<name::Name, Object, _, DirectHandle<name::Name>>(direct_handle_tagged::<Object, _, Handle<Object>>(
                self.current_keys.get(self.current_key_index as u32),
                self.isolate,
            ))
        }
    }

    pub unsafe fn name(&self) -> Local<Name> { Utils::to_local_name(self.raw_name()) }

    pub unsafe fn attributes(&self) -> Maybe<u32> {
        let receiver = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(
            self.prototype_iterator.p(),
        );
        let result = JSReceiver::get_property_attributes_isolate(self.isolate, receiver, self.raw_name());
        if result.is_nothing() {
            return nothing::<PropertyAttribute>();
        }
        just(result.from_just())
    }

    pub unsafe fn descriptor(&self) -> Maybe<PropertyDescriptor> {
        let receiver = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(
            self.prototype_iterator.p(),
        );
        let mut descriptor = property_descriptor::PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
            self.isolate,
            receiver,
            DirectHandle::from_direct_handle_name(self.raw_name()),
            descriptor.p(),
        );
        if did_get_descriptor.is_nothing() {
            return nothing::<PropertyDescriptor>();
        }
        if !did_get_descriptor.from_just() {
            // enumerable
            // configurable
            // writable
            // value
            // get
            // set
            return just_4(Ptr::to(&mut {
                let mut v = rt::room!(PropertyDescriptor);
                v.bits = 0;
                v.value = Local::<Value>::new();
                v.get = Local::<Value>::new();
                v.set = Local::<Value>::new();
                v
            }));
        }
        // DCHECK(did_get_descriptor.from_just());
        just_4::<PropertyDescriptor>(Ptr::to(&mut {
            let mut v = rt::room!(PropertyDescriptor);
            v.bits = 0;
            v.set_enumerable(descriptor.enumerable());
            v.set_has_enumerable(descriptor.has_enumerable());
            v.set_configurable(descriptor.configurable());
            v.set_has_configurable(descriptor.has_configurable());
            v.set_writable(descriptor.writable());
            v.set_has_writable(descriptor.has_writable());
            v.value =
                if descriptor.has_value() { Utils::to_local_js_any(descriptor.value()) } else { Local::<Value>::new() };
            v.get = if descriptor.has_get() { Utils::to_local_smi(descriptor.get()) } else { Local::<Value>::new() };
            v.set = if descriptor.has_set() { Utils::to_local_smi(descriptor.set()) } else { Local::<Value>::new() };
            v
        }))
    }

    pub unsafe fn is_own(&self) -> bool { self.is_own }

    pub unsafe fn is_array_index(&self) -> bool {
        if self.stage == Self::EXOTIC_INDICES {
            return true;
        }
        rt::local!(key = PropertyKey::construct_direct_handle(self.isolate, self.raw_name()));
        key.is_element()
    }

    pub unsafe fn fill_keys_for_current_prototype_and_stage(&self) -> bool {
        self.m().current_key_index = 0;
        self.m().current_keys = self.isolate.factory().empty_fixed_array();
        self.m().current_keys_length = 0;
        if self.is_done {
            return true;
        }
        let receiver = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(
            self.prototype_iterator.p(),
        );
        if self.stage == Self::EXOTIC_INDICES {
            if self.skip_indices || !is_js_typed_array_heap_object(receiver.deref().base) {
                return true;
            }
            let typed_array = cast::<JSTypedArray, JSReceiver, _, DirectHandle<JSTypedArray>>(receiver);
            self.m().current_keys_length = if typed_array.was_detached() { 0 } else { typed_array.get_length() };
            return true;
        }
        if is_js_deferred_module_namespace_heap_object(receiver.deref().base)
            && !matches!(
                cast::<JSDeferredModuleNamespace, JSReceiver, _, DirectHandle<JSDeferredModuleNamespace>>(receiver)
                    .module()
                    .status(),
                ModuleStatus::Evaluated
            )
        {
            return true;
        }
        let filter: PropertyFilter =
            if self.stage == Self::ENUMERABLE_STRINGS { ENUMERABLE_STRINGS } else { ALL_PROPERTIES };
        if KeyAccumulator::get_keys_isolate(
            self.isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            filter,
            GetKeysConversion::ConvertToString,
            false,
            self.skip_indices || is_js_typed_array_heap_object(receiver.deref().base),
        )
        .to_handle(self.current_keys.p())
        {
            self.m().current_keys_length = *Ptr::to(&mut self.current_keys.ulength()).value_move() as usize;
            return true;
        }
        false
    }

    pub unsafe fn should_move_to_next_stage(&self) -> bool {
        !self.is_done && self.current_key_index >= self.current_keys_length
    }
}

pub unsafe fn get_native_accessor_descriptor_internal(
    object: DirectHandle<JSReceiver>,
    name: DirectHandle<name::Name>,
) -> Flags<NativeAccessorType, i32> {
    let isolate = Isolate::Current();
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    if key.is_element() {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(object),
            *key,
            LookupIteratorConfiguration::OWN
        )
    );
    if !it.is_found() {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if !matches!(it.state(), LookupIteratorState::ACCESSOR) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let structure = LookupIterator::get_accessors(it.raw());
    if !is_accessor_info(structure.deref_object()) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let result = <Flags<NativeAccessorType, i32>>::new();
    if structure.deref_object().eq(isolate.factory().value_unavailable_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(
            NativeAccessorType::IsValueUnavailable,
        );
    }
    if structure.deref_object().eq(isolate.factory().arguments_iterator_accessor().deref().base.base) {
        // not used
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().array_length_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().bound_function_length_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().bound_function_name_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().function_name_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().function_length_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().function_prototype_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().module_namespace_property_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().string_length_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().value_unavailable_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().wrapped_function_length_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().wrapped_function_name_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().eq(isolate.factory().lazy_closure_accessor().deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let accessor_info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(structure);
    if accessor_info.has_getter(isolate) {
        result.bitor_assign(NativeAccessorType::HasGetter);
    }
    if accessor_info.has_setter(isolate) {
        result.bitor_assign(NativeAccessorType::HasSetter);
    }
    result
}

impl DebugPropertyIterator {
    pub unsafe fn calculate_native_accessor_flags(&self) {
        if self.calculated_native_accessor_flags {
            return;
        }
        if self.stage == Self::EXOTIC_INDICES {
            self.m().native_accessor_flags = 0;
        } else {
            let receiver = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(
                self.prototype_iterator.p(),
            );
            self.m().native_accessor_flags =
                get_native_accessor_descriptor_internal(receiver, self.raw_name()).to_mask_type();
        }
        self.m().calculated_native_accessor_flags = true;
    }
}

// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-wasm-objects-inl.h, src/debug/debug-wasm-objects.cc, src/debug/debug-wasm-objects.h
// What libv8.so has in another form than src/debug/debug_wasm_objects.rs, or alone.

use super::*;

impl IndexedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(<NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }>>::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<FunctionsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<FunctionsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<FunctionsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *GLOBALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(<NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }>>::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<GlobalsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<GlobalsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<GlobalsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *LOCALS_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_c), None, Some(Self::indexed_query_c), None, Some(NamedDebugProxy::<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::indexed_enumerator_c), None, Some(Self::indexed_descriptor_c), Local::<Data>::new(), property_handler_flags::HAS_NO_SIDE_EFFECT));
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<LocalsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<LocalsProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<LocalsProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *MEMORIES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(<NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }>>::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<MemoriesProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<MemoriesProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<MemoriesProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxy<StackProxy, { DebugProxyId::StackProxy as u32 }, FixedArray> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STACK_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(Self::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StackProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StackProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StackProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }
}

impl IndexedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *TABLES_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(<NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }>>::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<TablesProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<TablesProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<TablesProxy>(p0, p1) as u32
    }
}

impl IndexedDebugProxy<ArrayProxy, { DebugProxyId::ArrayProxy as u32 }, WasmArray> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *ARRAY_PROXY_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_getter_c),
                None,
                Some(Self::indexed_query_c),
                None,
                Some(Self::indexed_enumerator_c),
                None,
                Some(Self::indexed_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<ArrayProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<ArrayProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<ArrayProxy>(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }
}

impl IndexedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_c), None, Some(Self::indexed_query_c), None, Some(NamedDebugProxy::<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>::indexed_enumerator_c), None, Some(Self::indexed_descriptor_c), Local::<Data>::new(), property_handler_flags::HAS_NO_SIDE_EFFECT));
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            p0, p1,
        ) as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<
            StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>,
        >(p0, p1) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            p0, p1,
        ) as u32
    }
}

impl IndexedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                *STRUCT_PROXY_IMPL_CLASS_NAME.p(),
                NewStringType::Normal,
                -1,
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            FIELD_COUNT as i32,
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ))), &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(Some(Self::indexed_getter_c), None, Some(Self::indexed_query_c), None, Some(NamedDebugProxy::<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>::indexed_enumerator_c), None, Some(Self::indexed_descriptor_c), Local::<Data>::new(), property_handler_flags::HAS_NO_SIDE_EFFECT));
        templ
    }

    pub unsafe extern "C" fn indexed_getter_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_getter::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(p0, p1)
            as u32
    }

    pub unsafe extern "C" fn indexed_descriptor_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_descriptor::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            p0, p1,
        ) as u32
    }

    pub unsafe extern "C" fn indexed_query_c(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_query::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(p0, p1)
            as u32
    }
}

impl NamedDebugProxy<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<FunctionsProxy, { DebugProxyId::FunctionsProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<FunctionsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<FunctionsProxy>(p0)
    }
}

impl NamedDebugProxy<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<GlobalsProxy, { DebugProxyId::GlobalsProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<GlobalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<GlobalsProxy>(p0)
    }
}

impl NamedDebugProxy<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<LocalsProxy, { DebugProxyId::LocalsProxy as u32 }, FixedArray>::create_template(
            isolate,
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<LocalsProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<LocalsProxy>(p0)
    }
}

impl NamedDebugProxy<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<MemoriesProxy, { DebugProxyId::MemoriesProxy as u32 }, WasmInstanceObject>::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<MemoriesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<MemoriesProxy>(p0)
    }
}

impl NamedDebugProxy<TablesProxy, { DebugProxyId::TablesProxy as u32 }> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ =
            IndexedDebugProxy::<TablesProxy, { DebugProxyId::TablesProxy as u32 }, WasmInstanceObject>::create_template(
                isolate,
            );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<TablesProxy>(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<TablesProxy>(p0)
    }
}

impl NamedDebugProxy<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>::create_template(isolate);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<StructProxyImpl<CustomMapProxy, { DebugProxyId::CustomMapProxy as u32 }, WasmCustomMap>>(
            p0,
        )
    }
}

impl NamedDebugProxy<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct> {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = IndexedDebugProxy::<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>::create_template(
            isolate,
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                Some(Self::named_query_c),
                None,
                Some(Self::named_enumerator_c),
                None,
                Some(Self::named_descriptor_c),
                Local::<Data>::new(),
                property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn indexed_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_enumerator(p0)
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_query_c(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_query::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_descriptor_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_descriptor::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(
            rt::same_bytes(p0),
            p1,
        ) as u32
    }

    pub unsafe extern "C" fn named_enumerator_c(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_enumerator::<StructProxyImpl<StructProxy, { DebugProxyId::StructProxy as u32 }, WasmStruct>>(p0)
    }
}

impl<T: Copy, const ID: u32, Provider: Copy> NamedDebugProxy<T, ID, Provider> {
    #[inline]
    pub unsafe fn indexed_enumerator(info: *const PropertyCallbackInfo<Array>) {
        ReturnValue::<Array>::set_local::<Array>(
            &mut PropertyCallbackInfo::<Array>::get_return_value(info),
            Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0),
        );
    }
}

impl ContextProxy {
    #[inline]
    pub unsafe fn create_template(isolate: *mut v8_isolate::Isolate) -> Local<FunctionTemplate> {
        let templ = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_getter_c),
                None,
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::ONLY_INTERCEPT_STRINGS | property_handler_flags::HAS_NO_SIDE_EFFECT,
            ),
        );
        templ
    }

    pub unsafe extern "C" fn named_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_getter(rt::same_bytes(p0), p1) as u32
    }
}

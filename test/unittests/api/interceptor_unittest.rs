// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/interceptor-unittest.cc

use std::ptr;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{IntegrityLevel, NONE, Object, PropertyDescriptor, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, String, Symbol};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, Intrinsic,
    NamedPropertyHandlerConfiguration, ObjectTemplate, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::{
    UniquePtrInterceptorLoggingTestDispatchTestTest, UniquePtrInterceptorTestFreezeApiObjectWithInterceptorTest,
    UniquePtrInterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListDisabledFlagTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListEnabledFlagTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListMissingCallbackTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListReceiverModificationTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest, allocator, make_unique,
};
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_string, string};
use crate::lib::vector::vector;
use crate::src::api::api::{Holder, Utils};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::{Map, is_js_interceptor_map};
use crate::src::objects::tagged::Tagged;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_interceptor_logging_test, get_type_id_test_with_context,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithNativeContext, TestWithPlatform, WithIsolateMixin,
    get_data, get_data_value, make_data,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2, assert_eq_3,
    assert_false, assert_false_2, assert_true, assert_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Intercepted::No
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestFreezeApiObjectWithInterceptorTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestFreezeApiObjectWithInterceptorTest, base: TestWithContext);

impl InterceptorTestFreezeApiObjectWithInterceptorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let tmpl = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        tmpl.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            Some(named_getter_plain),
            None,
            None,
            None,
            None,
            Local::new(),
            property_handler_flags::NONE,
        )));
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        assert_true!(
            obj.set_integrity_level(self.context(), IntegrityLevel::Frozen).is_nothing(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"obj->SetIntegrityLevel(context(), IntegrityLevel::kFrozen).IsNothing()",
            39
        );
        assert_true_2!(
            try_catch.has_caught(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"try_catch.HasCaught()",
            40
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreezeApiObjectWithInterceptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 29)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 29), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 29), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestFreezeApiObjectWithInterceptorTest>(TestFactoryImpl::<InterceptorTestFreezeApiObjectWithInterceptorTest>::new_interceptor_test_freeze_api_object_with_interceptor_test())).0).release().cast())
    };
}

impl InterceptorTestFreezeApiObjectWithInterceptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_TEST_FREEZE_API_OBJECT_WITH_INTERCEPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestFreezeApiObjectWithInterceptorTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub delete: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub set_up: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub tear_down: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub test_body: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub setup: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_FREEZE_API_OBJECT_WITH_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestFreezeApiObjectWithInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestFreezeApiObjectWithInterceptorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_descriptor(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_descriptor(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let isolate = info.get_isolate();
    let mut names: [Local<Name>; 4] = [
        Local::<Name>::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"enumerable".p(), NewStringType::Normal, -1))
                .to_local_checked(),
        ),
        Local::<Name>::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"configurable".p(), NewStringType::Normal, -1))
                .to_local_checked(),
        ),
        Local::<Name>::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"writable".p(), NewStringType::Normal, -1)).to_local_checked(),
        ),
        Local::<Name>::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"value".p(), NewStringType::Normal, -1)).to_local_checked(),
        ),
    ];
    let mut values: [Local<Value>; 4] = [
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_number(Number::make_i32(isolate, 42)),
    ];
    // The prototype must be an Object, so that `Object.prototype.get` can be
    // looked up.
    let descriptor = Object::make_with_prototype_or_null(
        isolate,
        Local::from_local_object(Object::make(isolate)),
        names.p().cast(),
        values.p().cast(),
        4,
    );
    Ptr::to(&mut info.get_return_value()).set_local(descriptor);
    Intercepted::Yes
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest, base: TestWithContext);

impl InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let tmpl = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        tmpl.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            Some(named_descriptor_plain),
            None,
            None,
            None,
            Local::new(),
            property_handler_flags::NONE,
        )));
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        TestWithIsolate::try_run_js(self, c"Object.prototype.get = 3;obj.x = 4;".p());
        assert_true_2!(
            try_catch.has_caught(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"try_catch.HasCaught()",
            84
        );
    }
}

pub static INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_get_property_descriptor_with_object_prototype_props_test_test_info() {
    *INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetPropertyDescriptorWithObjectPrototypeProps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 70), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest>(TestFactoryImpl::<InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest>::new_interceptor_test_get_property_descriptor_with_object_prototype_props_test())).0).release().cast())
    };
}

impl InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub delete: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub set_up: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub tear_down: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub test_body: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub setup: unsafe fn(
        *mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorData {
    pub call_count: i32,
    pub items: vector<i32, allocator<i32>>,
}

impl InterceptorData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { call_count: 0, items: vector::from_initializer_list(initializer_list::<i32>::of(&[11, 22, 33])) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.items.destroy(); }
}

impl rt::Destroy for InterceptorData {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterceptorData) { InterceptorData::destroy(&*this) }
}

pub unsafe fn length_getter(info: Ptr<FunctionCallbackInfo<Value>>) {
    let data = get_data_value(info);
    Ptr::to(&mut info.get_return_value()).set_u32(data.items.size() as u32);
}

pub unsafe fn length_getter_plain(p0: *const FunctionCallbackInfo<Value>) { length_getter(Ptr::new(p0)) }

pub unsafe fn indexed_iterable_to_list_callback(info: Ptr<PropertyCallbackInfo<Value>>) {
    let data = get_data::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
    data.m().call_count = data.call_count.wrapping_add(1);
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let length = data.items.size();
    let mut index: usize = 0;
    let index = index.p();
    let array = Array::make_context(
        context,
        length,
        Ptr::to(
            &mut rt::scoped::<function_3<MaybeLocal<Value>>>(rt::function!(move || -> MaybeLocal<Value> {
                if *index < data.items.size() {
                    return MaybeLocal::from_local_2(Integer::make(
                        isolate,
                        *data.items.index_mut({
                            let v = *index;
                            *index.m() = v.wrapping_add(1);
                            v
                        }),
                    ));
                }
                MaybeLocal::<Value>::new()
            }))
            .0,
        ),
    )
    .to_local_checked();
    Ptr::to(&mut info.get_return_value()).set_local(array);
}

pub unsafe fn indexed_iterable_to_list_callback_plain(p0: *const PropertyCallbackInfo<Value>) {
    indexed_iterable_to_list_callback(Ptr::new(p0))
}

pub unsafe fn indexed_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let data = get_data::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
    if (index as usize) < data.items.size() {
        Ptr::to(&mut info.get_return_value()).set_i32(*data.items.index_mut(index as usize));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    let data = get_data::<_, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    if (index as usize) < data.items.size() {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query(p0, Ptr::new(p1)) as u32
}

pub unsafe fn create_iterable_to_list_interceptor_template(
    isolate: Ptr<Isolate>,
    data: Ptr<InterceptorData>,
    has_callback: bool,
) -> Local<FunctionTemplate> {
    let tmpl = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let data_val = Local::<Value>::from_local_external(make_data(isolate, data.cast()));
    tmpl.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor_and_index_of(
            Some(indexed_getter_plain),
            None,
            Some(indexed_query_plain),
            None,
            None,
            None,
            None,
            None,
            if has_callback { Some(indexed_iterable_to_list_callback_plain) } else { None },
            Local::<Data>::from_local_value(data_val),
            property_handler_flags::NONE,
        ),
    ));
    let length_getter = FunctionTemplate::make(
        isolate,
        Some(length_getter_plain),
        Local::<Data>::from_local_value(data_val),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    tmpl.prototype_template().set(
        Local::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        )),
        Local::from_local_integer(Integer::make(isolate, 42)),
        NONE,
    );
    tmpl.prototype_template().set_accessor_property(
        Local::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            Ptr::new(rt::literal(b"bar\0")),
            NewStringType::Normal,
        )),
        length_getter,
        Local::new(),
        NONE,
    );
    tmpl.prototype_template().set_intrinsic_data_property(
        Local::from_local_symbol(Symbol::get_iterator(isolate)),
        Intrinsic::ArrayProto_values,
        NONE,
    );
    tmpl.prototype_template().set_accessor_property(
        Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
            isolate,
            Ptr::new(rt::literal(b"length\0")),
            NewStringType::Normal,
        )),
        length_getter,
        Local::new(),
        NONE,
    );
    tmpl
}

pub unsafe fn check_fast_iteration_results(
    test: Ptr<TestWithContext>,
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    var_name: Ptr<i8>,
    data: Ptr<InterceptorData>,
    expected_fast: bool,
) {
    let initial_count = data.call_count;
    let expected_length = data.items.size() as u32;
    let mut code_from = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_value(c"Array.from(".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), var_name));
        add_string(code_from.p(), t_2, c")".p());
    }
    let _code_from = rt::guard(code_from.p());
    let res_from = TestWithIsolate::run_js(&*test, code_from.c_str());
    assert_true!(res_from.is_array(), c"../../test/unittests/api/interceptor-unittest.cc", c"res_from->IsArray()", 173);
    let arr_from = res_from.as_array_();
    let mut code_spread = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_value(c"((...args) => args)(...".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), var_name));
        add_string(code_spread.p(), t_2, c")".p());
    }
    let _code_spread = rt::guard(code_spread.p());
    let res_spread = TestWithIsolate::run_js(&*test, code_spread.c_str());
    assert_true!(
        res_spread.is_array(),
        c"../../test/unittests/api/interceptor-unittest.cc",
        c"res_spread->IsArray()",
        179
    );
    let arr_spread = res_spread.as_array_();
    if expected_fast {
        assert_eq_2!(
            Ptr::to(&mut initial_count.wrapping_add(2)),
            data.call_count.p(),
            i32,
            i32,
            c"initial_count + 2",
            c"data->call_count",
            c"../../test/unittests/api/interceptor-unittest.cc",
            183
        );
    } else {
        assert_eq_2!(
            initial_count.p(),
            data.call_count.p(),
            i32,
            i32,
            c"initial_count",
            c"data->call_count",
            c"../../test/unittests/api/interceptor-unittest.cc",
            185
        );
    }
    assert_eq_3!(
        expected_length.p(),
        Ptr::to(&mut arr_from.length()),
        c"expected_length",
        c"arr_from->Length()",
        c"../../test/unittests/api/interceptor-unittest.cc",
        188
    );
    for i in 0..expected_length {
        assert_eq_2!(
            data.items.index_mut(i as usize),
            Ptr::to(&mut Ptr::to(&mut arr_from.get_u32(context, i)).to_local_checked().as_integer().value()),
            i32,
            isize,
            c"data->items[i]",
            c"arr_from->Get(context, i).ToLocalChecked().As<Integer>()->Value()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            192
        );
    }
    assert_eq_3!(
        expected_length.p(),
        Ptr::to(&mut arr_spread.length()),
        c"expected_length",
        c"arr_spread->Length()",
        c"../../test/unittests/api/interceptor-unittest.cc",
        195
    );
    for i in 0..expected_length {
        assert_eq_2!(
            data.items.index_mut(i as usize),
            Ptr::to(&mut Ptr::to(&mut arr_spread.get_u32(context, i)).to_local_checked().as_integer().value()),
            i32,
            isize,
            c"data->items[i]",
            c"arr_spread->Get(context, i).ToLocalChecked().As<Integer>()->Value()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            199
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // Enabled flag state: callback called for Array.from and spread.
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj".p(),
            data.p(),
            true,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_enabled_flag_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_EnabledFlag".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 205), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListEnabledFlagTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_enabled_flag_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
    pub unsafe fn test_body(&self) {
        rt::object!(disable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), false));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // Disabled flag state: callback not called.
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj".p(),
            data.p(),
            false,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_disabled_flag_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_DisabledFlag".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 220)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 220), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 220), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListDisabledFlagTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_disabled_flag_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // Fresh state: callback called for Array.from and spread.
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj".p(),
            data.p(),
            true,
        );
        // Invalidate: add an own property to receiver.
        TestWithIsolate::run_js(self, c"obj.foo = 'bar';".p());
        // Invalidated state: callback not called.
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj".p(),
            data.p(),
            false,
        );
        let i_obj =
            cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj.deref()));
        let map = i_obj.map();
        assert_true!(
            is_js_interceptor_map(map),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i::IsJSInterceptorMap(map)",
            260
        );
        assert_false_2!(
            cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(map).supports_fast_iterable_to_list(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()",
            262
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_receiver_modification_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_ReceiverModification".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 236), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListReceiverModificationTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_receiver_modification_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // Prototype property modifications that don't shadow length or
        // Symbol.iterator can be healed lazily.
        TestWithIsolate::run_js(self, c"Object.getPrototypeOf(obj).foo = 42;".p());
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj".p(),
            data.p(),
            true,
        );
        {
            let i_obj =
                cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj.deref()));
            let map = i_obj.map();
            assert_true!(
                is_js_interceptor_map(map),
                c"../../test/unittests/api/interceptor-unittest.cc",
                c"i::IsJSInterceptorMap(map)",
                288
            );
            assert_true_2!(
                cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(map).supports_fast_iterable_to_list(),
                c"../../test/unittests/api/interceptor-unittest.cc",
                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()",
                290
            );
        }
        // Modifying the length property invalidates the fast interceptor iteration.
        TestWithIsolate::run_js(
            self,
            c"Object.defineProperty(Object.getPrototypeOf(obj), 'length', {get: () => 0});".p(),
        );
        let initial_count = data.call_count;
        let res_from = TestWithIsolate::run_js(self, c"Array.from(obj)".p());
        assert_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut res_from.as_array_().length()),
            c"0u",
            c"res_from.As<Array>()->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            300
        );
        let res_spread = TestWithIsolate::run_js(self, c"((...args) => args)(...obj)".p());
        assert_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut res_spread.as_array_().length()),
            c"0u",
            c"res_spread.As<Array>()->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            302
        );
        // Interceptor callback should not be called because length is 0.
        assert_eq!(
            initial_count.p(),
            data.call_count.p(),
            i32,
            i32,
            c"initial_count",
            c"data.call_count",
            c"../../test/unittests/api/interceptor-unittest.cc",
            305
        );
        let i_obj =
            cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj.deref()));
        let map = i_obj.map();
        assert_true!(
            is_js_interceptor_map(map),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i::IsJSInterceptorMap(map)",
            311
        );
        assert_false_2!(
            cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(map).supports_fast_iterable_to_list(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()",
            313
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_prototype_modification_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_PrototypeModification".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 267), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_prototype_modification_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl_no_cb = create_iterable_to_list_interceptor_template(
            TestWithIsolate::isolate(self),
            data.p(),
            /* has_callback= */ false,
        );
        let ctor_no_cb = Ptr::to(&mut tmpl_no_cb.get_function(self.context())).to_local_checked();
        let obj_no_cb = Ptr::to(&mut ctor_no_cb.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj_no_cb".p(), Local::from_local_object(obj_no_cb));
        // Interceptor without callback uses slow path.
        check_fast_iteration_results(
            self.p().cast(),
            TestWithIsolate::isolate(self),
            self.context(),
            c"obj_no_cb".p(),
            data.p(),
            false,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_missing_callback_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_MissingCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 317), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListMissingCallbackTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_missing_callback_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"data.call_count",
            c"0",
            c"../../test/unittests/api/interceptor-unittest.cc",
            344
        );
        // 1. Make sure the interceptor's prototype is still in setup mode.
        let prototype = obj.get_prototype().as_();
        let i_prototype = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(
            prototype.deref(),
        ));
        assert_true!(
            i_prototype.map().is_dictionary_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->is_dictionary_map()",
            350
        );
        assert_false!(
            i_prototype.map().should_be_fast_prototype_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->should_be_fast_prototype_map()",
            351
        );
        // 2. Make Symbol.iterator mutable but keep the value unchanged.
        TestWithIsolate::run_js(self, c"\n      var proto = Object.getPrototypeOf(obj);\n      proto[Symbol.iterator] = function() {};\n      proto[Symbol.iterator] = Array.prototype.values;\n    ".p());
        data.call_count = 0;
        // 3. Trigger fast path and let it switch the prototype to fast mode and
        // perform the necessary checks.
        TestWithIsolate::run_js(self, c"Array.from(obj);".p());
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"data.call_count",
            c"1",
            c"../../test/unittests/api/interceptor-unittest.cc",
            364
        );
        assert_true!(
            i_prototype.map().should_be_fast_prototype_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->should_be_fast_prototype_map()",
            365
        );
        assert_eq!(
            Ptr::to(&mut !false),
            Ptr::to(&mut i_prototype.has_fast_properties()),
            bool,
            bool,
            c"!false",
            c"i_prototype->HasFastProperties()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            367
        );
        // 4. Modify Symbol.iterator again, the fast path shouldn't be taken.
        TestWithIsolate::run_js(self, c"proto[Symbol.iterator] = function*() { yield 42; };".p());
        data.call_count = 0;
        // 5. Array.from should now use the custom iterator.
        let res = TestWithIsolate::run_js(self, c"Array.from(obj)".p());
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"data.call_count",
            c"0",
            c"../../test/unittests/api/interceptor-unittest.cc",
            375
        );
        assert_true!(res.is_array(), c"../../test/unittests/api/interceptor-unittest.cc", c"res->IsArray()", 376);
        let arr = res.as_array_();
        // With the bug, arr->Length() will be 3 and arr[0] will be 11.
        // We want to write a failing test, so we assert what it SHOULD be,
        // and the bug will cause the assertion to fail.
        assert_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut arr.length()),
            c"1u",
            c"arr->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            382
        );
        assert_eq_2!(
            Ptr::to(&mut 42),
            Ptr::to(&mut Ptr::to(&mut arr.get_u32(self.context(), 0)).to_local_checked().as_integer().value()),
            i32,
            isize,
            c"42",
            c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            383
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_validity_cell_bypass_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_ValidityCellBypass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 334)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 334), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 334), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_validity_cell_bypass_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        let prototype = obj.get_prototype().as_();
        let i_prototype = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(
            prototype.deref(),
        ));
        assert_true!(
            i_prototype.map().is_dictionary_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->is_dictionary_map()",
            401
        );
        assert_false!(
            i_prototype.map().should_be_fast_prototype_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->should_be_fast_prototype_map()",
            402
        );
        // Accessing a property on the prototype via LoadIC (without calling
        // Array.from or spread) must transition the prototype out of setup mode.
        let res = TestWithIsolate::run_js(self, c"obj.length".p());
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut res.as_integer().value()),
            i32,
            isize,
            c"3",
            c"res.As<Integer>()->Value()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            407
        );
        assert_eq!(
            Ptr::to(&mut 0),
            data.call_count.p(),
            i32,
            i32,
            c"0",
            c"data.call_count",
            c"../../test/unittests/api/interceptor-unittest.cc",
            408
        );
        assert_true!(
            i_prototype.map().should_be_fast_prototype_map(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"i_prototype->map()->should_be_fast_prototype_map()",
            409
        );
        assert_eq_2!(
            Ptr::to(&mut !false),
            Ptr::to(&mut i_prototype.has_fast_properties()),
            bool,
            bool,
            c"!false",
            c"i_prototype->HasFastProperties()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            411
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_prototype_becomes_fast_on_property_access_test_test_info()
 {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 387)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 387), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 387), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_prototype_becomes_fast_on_property_access_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable {
    pub destroy:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub tear_down:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub test_body:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_VTABLE: rt::Const<(rt::VTable<InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // 1. Trigger fast path and create validity cell.
        TestWithIsolate::run_js(self, c"Array.from(obj);".p());
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"data.call_count",
            c"1",
            c"../../test/unittests/api/interceptor-unittest.cc",
            427
        );
        // 2. Change prototype to an object with a custom iterator.
        TestWithIsolate::run_js(self, c"\n      var custom_proto = {\n        [Symbol.iterator]: function*() { yield 99; }\n      };\n      Object.setPrototypeOf(obj, custom_proto);\n    ".p());
        data.call_count = 0;
        // 3. Array.from should not take the fast path and must use the custom
        // iterator.
        let res = TestWithIsolate::run_js(self, c"Array.from(obj)".p());
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"data.call_count",
            c"0",
            c"../../test/unittests/api/interceptor-unittest.cc",
            441
        );
        assert_true!(res.is_array(), c"../../test/unittests/api/interceptor-unittest.cc", c"res->IsArray()", 442);
        let arr = res.as_array_();
        assert_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut arr.length()),
            c"1u",
            c"arr->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            444
        );
        assert_eq!(
            Ptr::to(&mut 99),
            Ptr::to(&mut Ptr::to(&mut arr.get_u32(self.context(), 0)).to_local_checked().as_integer().value()),
            i32,
            isize,
            c"99",
            c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            445
        );
        // 4. Change prototype to null.
        TestWithIsolate::run_js(self, c"Object.setPrototypeOf(obj, null);".p());
        data.call_count = 0;
        let res_null = TestWithIsolate::run_js(self, c"Array.from(obj)".p());
        assert_eq!(
            data.call_count.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"data.call_count",
            c"0",
            c"../../test/unittests/api/interceptor-unittest.cc",
            451
        );
        assert_true!(
            res_null.is_array(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"res_null->IsArray()",
            452
        );
        assert_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut res_null.as_array_().length()),
            c"0u",
            c"res_null.As<Array>()->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            453
        );
        let is_error = TestWithIsolate::run_js(self, c"\n      try {\n        ((...args) => args)(...obj);\n        false;\n      } catch (e) {\n        e instanceof TypeError;\n      }\n    ".p());
        assert_true_2!(
            is_error.is_true(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"is_error->IsTrue()",
            463
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_set_prototype_bypass_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_SetPrototypeBypass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 414)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 414), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 414), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_set_prototype_bypass_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
    pub base: TestWithContext,
}

rt::derives!(InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest, base: TestWithContext);

impl InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(enable_flag = FlagScope::<bool>::construct(V8_FLAGS.p().fast_api_iterable_to_list.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(InterceptorData, data = InterceptorData::new());
        let tmpl = create_iterable_to_list_interceptor_template(TestWithIsolate::isolate(self), data.p(), true);
        let ctor = Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked();
        let obj = Ptr::to(&mut ctor.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"obj".p(), Local::from_local_object(obj));
        // Invalidate the ArrayIterator protector.
        TestWithIsolate::run_js(
            self,
            c"Object.getPrototypeOf([][Symbol.iterator]()).next = function(){return {done:true}};".p(),
        );
        let initial_count = data.call_count;
        let res_from = TestWithIsolate::run_js(self, c"Array.from(obj)".p());
        assert_true!(
            res_from.is_array(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"res_from->IsArray()",
            486
        );
        let arr_from = res_from.as_array_();
        assert_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut arr_from.length()),
            c"0u",
            c"arr_from->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            488
        );
        let res_spread = TestWithIsolate::run_js(self, c"((...a)=>a)(...obj)".p());
        assert_true!(
            res_spread.is_array(),
            c"../../test/unittests/api/interceptor-unittest.cc",
            c"res_spread->IsArray()",
            491
        );
        let arr_spread = res_spread.as_array_();
        assert_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut arr_spread.length()),
            c"0u",
            c"arr_spread->Length()",
            c"../../test/unittests/api/interceptor-unittest.cc",
            493
        );
        assert_eq_2!(
            initial_count.p(),
            data.call_count.p(),
            i32,
            i32,
            c"initial_count",
            c"data.call_count",
            c"../../test/unittests/api/interceptor-unittest.cc",
            495
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_array_iterator_protector_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IndexedInterceptorIterableToList_ArrayIteratorProtector".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 467)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 467), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 467), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest>(TestFactoryImpl::<InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_array_iterator_protector_test())).0).release().cast())
    };
}

impl InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// namespace internal {

pub const TEST_INTERCEPTOR_TAG: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest {
    pub base: TestWithNativeContext,
    pub log_is_empty: bool,
    pub log: stringstream,
}

rt::derives!(InterceptorLoggingTest, base: TestWithNativeContext);

impl InterceptorLoggingTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERCEPTOR_LOGGING_TEST_VTABLE));
        self.log.destroy();
        TestWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERCEPTOR_LOGGING_TEST_VTABLE));
        self.m().log_is_empty = false;
        self.log.construct();
    }

    pub const TEST_INDEX: i32 = 0;

    #[inline]
    pub unsafe fn named_property_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        Self::log_callback(info, c"named getter".p());
        Intercepted::No
    }

    pub unsafe fn named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_property_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn named_property_setter(
        name: Local<Name>,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        Self::log_callback(info, c"named setter".p());
        Intercepted::No
    }

    pub unsafe fn named_property_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::named_property_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
    }

    #[inline]
    pub unsafe fn named_property_query(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
        Self::log_callback(info, c"named query".p());
        Intercepted::No
    }

    pub unsafe fn named_property_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_property_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn named_property_deleter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
        Self::log_callback(info, c"named deleter".p());
        Intercepted::No
    }

    pub unsafe fn named_property_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::named_property_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn named_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
        Self::log_callback(info, c"named enumerator".p());
    }

    pub unsafe fn named_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::named_property_enumerator(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn named_property_definer(
        name: Local<Name>,
        desc: Ptr<PropertyDescriptor>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        Self::log_callback(info, c"named definer".p());
        Intercepted::No
    }

    pub unsafe fn named_property_definer_plain(
        p0: usize,
        p1: *const PropertyDescriptor,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) -> u32 {
        Self::named_property_definer(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
    }

    #[inline]
    pub unsafe fn named_property_descriptor(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        Self::log_callback(info, c"named descriptor".p());
        Intercepted::No
    }

    pub unsafe fn named_property_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_property_descriptor(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        Self::log_callback(info, c"indexed getter".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_property_getter(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_setter(
        index: u32,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        Self::log_callback(info, c"indexed setter".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::indexed_property_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
        Self::log_callback(info, c"indexed query".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_property_query(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_deleter(index: u32, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
        Self::log_callback(info, c"indexed deleter".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::indexed_property_deleter(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
        Self::log_callback(info, c"indexed enumerator".p());
    }

    pub unsafe fn indexed_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
        Self::indexed_property_enumerator(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn indexed_property_definer(
        index: u32,
        desc: Ptr<PropertyDescriptor>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        Self::log_callback(info, c"indexed definer".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_definer_plain(
        p0: u32,
        p1: *const PropertyDescriptor,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) -> u32 {
        Self::indexed_property_definer(p0, Ptr::new(p1), Ptr::new(p2)) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_descriptor(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        Self::log_callback(info, c"indexed descriptor".p());
        Intercepted::No
    }

    pub unsafe fn indexed_property_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_property_descriptor(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn log_callback<T: Copy>(info: Ptr<PropertyCallbackInfo<T>>, callback_name: Ptr<i8>)
    where
        PropertyCallbackInfo<T>: Holder,
    {
        let test = <PropertyCallbackInfo<T> as Holder>::holder(&info)
            .get_aligned_pointer_from_internal_field(Self::TEST_INDEX, TEST_INTERCEPTOR_TAG)
            .cast::<Self>();
        test.log(callback_name);
    }

    #[inline]
    pub unsafe fn log(&self, callback_name: Ptr<i8>) {
        if self.log_is_empty {
            self.m().log_is_empty = false;
        } else {
            print_str(self.log.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
        }
        print_str(self.log.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), callback_name);
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        // Set up the object that supports full interceptors.
        let templ = ObjectTemplate::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Local::new(),
        );
        templ.set_internal_field_count(1);
        templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(Self::named_property_getter_plain),
            Some(Self::named_property_setter_plain),
            Some(Self::named_property_query_plain),
            Some(Self::named_property_deleter_plain),
            Some(Self::named_property_enumerator_plain),
            Some(Self::named_property_definer_plain),
            Some(Self::named_property_descriptor_plain),
            Local::new(),
            property_handler_flags::NONE,
        )));
        templ.set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_property_getter_plain),
                Some(Self::indexed_property_setter_plain),
                Some(Self::indexed_property_query_plain),
                Some(Self::indexed_property_deleter_plain),
                Some(Self::indexed_property_enumerator_plain),
                Some(Self::indexed_property_definer_plain),
                Some(Self::indexed_property_descriptor_plain),
                Local::new(),
                property_handler_flags::NONE,
            ),
        ));
        let instance = Ptr::to(&mut templ.new_instance(TestWithContext::context(self))).to_local_checked();
        instance.set_aligned_pointer_in_internal_field(Self::TEST_INDEX, self.p().cast(), TEST_INTERCEPTOR_TAG);
        TestWithContext::set_global_property(self, c"obj".p(), Local::from_local_object(instance));
    }

    #[inline]
    pub unsafe fn run(&self, ret: Ptr<string>, script: Ptr<i8>) {
        self.m().log_is_empty = true;
        self.log.str_with_string(Ptr::to(&mut rt::scoped(string::new()).0));
        rt::virtual_base::<stringstream, ios>(self.log.p(), -3).clear(ios_base::GOODBIT);
        self.run_js(script);
        self.log.str(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestVtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTest),
    pub delete: unsafe fn(*mut InterceptorLoggingTest),
    pub set_up: unsafe fn(*mut InterceptorLoggingTest),
    pub tear_down: unsafe fn(*mut InterceptorLoggingTest),
    pub test_body: unsafe fn(*mut InterceptorLoggingTest),
    pub setup: unsafe fn(*mut InterceptorLoggingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_LOGGING_TEST_VTABLE: rt::Const<(rt::VTable<InterceptorLoggingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterceptorLoggingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestDispatchTestTest {
    pub base: InterceptorLoggingTest,
}

rt::derives!(InterceptorLoggingTestDispatchTestTest, base: InterceptorLoggingTest);

impl InterceptorLoggingTestDispatchTestTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"for (var p in obj) {}".p());
                EqHelper::compare::<string, [i8; 37], ()>(
                    gtest_ar.p(),
                    c"Run(\"for (var p in obj) {}\")".p(),
                    c"\"indexed enumerator, named enumerator\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed enumerator, named enumerator\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        651,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.keys(obj)".p());
                EqHelper::compare::<string, [i8; 37], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.keys(obj)\")".p(),
                    c"\"indexed enumerator, named enumerator\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed enumerator, named enumerator\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        652,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"obj.foo".p());
                EqHelper::compare::<string, [i8; 13], ()>(
                    gtest_ar.p(),
                    c"Run(\"obj.foo\")".p(),
                    c"\"named getter\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named getter\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        654,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"obj[42]".p());
                EqHelper::compare::<string, [i8; 15], ()>(
                    gtest_ar.p(),
                    c"Run(\"obj[42]\")".p(),
                    c"\"indexed getter\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed getter\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        655,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"obj.foo = null".p());
                EqHelper::compare::<string, [i8; 44], ()>(
                    gtest_ar.p(),
                    c"Run(\"obj.foo = null\")".p(),
                    c"\"named setter, named descriptor, named query\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named setter, named descriptor, named query\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        658,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"obj[42] = null".p());
                EqHelper::compare::<string, [i8; 50], ()>(
                    gtest_ar.p(),
                    c"Run(\"obj[42] = null\")".p(),
                    c"\"indexed setter, indexed descriptor, indexed query\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed setter, indexed descriptor, indexed query\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        660,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.getOwnPropertyDescriptor(obj, 'foo')".p());
                EqHelper::compare::<string, [i8; 17], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 'foo')\")".p(),
                    c"\"named descriptor\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named descriptor\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        663,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.getOwnPropertyDescriptor(obj, 42)".p());
                EqHelper::compare::<string, [i8; 19], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 42)\")".p(),
                    c"\"indexed descriptor\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed descriptor\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        666,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.defineProperty(obj, 'foo', {value: 42})".p());
                EqHelper::compare::<string, [i8; 46], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.defineProperty(obj, 'foo', {value: 42})\")".p(),
                    c"\"named descriptor, named definer, named setter\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named descriptor, named definer, named setter\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        669,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.defineProperty(obj, 'foo', {get(){} })".p());
                EqHelper::compare::<string, [i8; 32], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){} })\")".p(),
                    c"\"named descriptor, named definer\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named descriptor, named definer\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        671,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.defineProperty(obj, 'foo', {set(value){}})".p());
                EqHelper::compare::<string, [i8; 32], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.defineProperty(obj, 'foo', {set(value){}})\")".p(),
                    c"\"named descriptor, named definer\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named descriptor, named definer\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        673,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})".p());
                EqHelper::compare::<string, [i8; 32], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})\")".p(),
                    c"\"named descriptor, named definer\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named descriptor, named definer\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        675,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.defineProperty(obj, 42, {value: 'foo'})".p());
                EqHelper::compare::<string, [i8; 52], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.defineProperty(obj, 42, {value: 'foo'})\")".p(),
                    c"\"indexed descriptor, \" \"indexed definer, indexed setter\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed descriptor, indexed definer, indexed setter\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                // then attempt definer first and fallback to setter.
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        680,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.prototype.propertyIsEnumerable.call(obj, 'a')".p());
                EqHelper::compare::<string, [i8; 12], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 'a')\")".p(),
                    c"\"named query\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named query\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        683,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.prototype.propertyIsEnumerable.call(obj, 42)".p());
                EqHelper::compare::<string, [i8; 14], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 42)\")".p(),
                    c"\"indexed query\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"indexed query\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        685,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.run(t.p(), c"Object.prototype.hasOwnProperty.call(obj, 'a')".p());
                EqHelper::compare::<string, [i8; 12], ()>(
                    gtest_ar.p(),
                    c"Run(\"Object.prototype.hasOwnProperty.call(obj, 'a')\")".p(),
                    c"\"named query\"".p(),
                    t.live(),
                    Ptr::new(rt::literal(b"named query\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".p(),
                        688,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.run(t.p(), c"Object.prototype.hasOwnProperty.call(obj, '42')".p());
            EqHelper::compare::<string, [i8; 14], ()>(
                gtest_ar.p(),
                c"Run(\"Object.prototype.hasOwnProperty.call(obj, '42')\")".p(),
                c"\"indexed query\"".p(),
                t.live(),
                Ptr::new(rt::literal(b"indexed query\0")),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/interceptor-unittest.cc".p(),
                    690,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interceptor_logging_test_dispatch_test_test_test_info() {
    *INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterceptorLoggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/interceptor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 649)).0), get_type_id_interceptor_logging_test(), SuiteApiResolver::<InterceptorLoggingTest>::get_set_up_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 649), SuiteApiResolver::<InterceptorLoggingTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/interceptor-unittest.cc".p(), 649), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterceptorLoggingTestDispatchTestTest>(TestFactoryImpl::<InterceptorLoggingTestDispatchTestTest>::new_interceptor_logging_test_dispatch_test_test())).0).release().cast())
    };
}

impl InterceptorLoggingTestDispatchTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterceptorLoggingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterceptorLoggingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestDispatchTestTestVtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub delete: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub set_up: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub tear_down: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub test_body: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub setup: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorLoggingTestDispatchTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterceptorLoggingTestDispatchTestTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut InterceptorLoggingTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

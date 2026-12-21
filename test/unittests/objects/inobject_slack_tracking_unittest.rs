// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/inobject-slack-tracking-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_local_handle::Local;
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrInObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest,
    UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicTest,
    UniquePtrInObjectSlackTrackingTestJSObjectBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSObjectBasicTest,
    UniquePtrInObjectSlackTrackingTestJSObjectComplexNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSObjectComplexTest, UniquePtrInObjectSlackTrackingTestLongSubclassChain1Test,
    UniquePtrInObjectSlackTrackingTestLongSubclassChain2Test, UniquePtrInObjectSlackTrackingTestLongSubclassChain3Test,
    UniquePtrInObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest,
    UniquePtrInObjectSlackTrackingTestRegress8853ClassConstructorTest,
    UniquePtrInObjectSlackTrackingTestRegress8853ClassHierarchyTest,
    UniquePtrInObjectSlackTrackingTestRegress8853FunctionConstructorTest,
    UniquePtrInObjectSlackTrackingTestSlowModeSubclassTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicTest,
    UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
    UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinTest, UniquePtrInObjectSlackTrackingTestSubclassesTest,
    allocator, make_unique,
};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{add_str_copy, add_string, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_lt, cmp_eq_impl_tagged_object, v8_fatal};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_heap_number};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_in_object_slack_tracking_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const MAX_INOBJECT_PROPERTIES: i32 = JSObject::MAX_IN_OBJECT_PROPERTIES;

pub unsafe fn open_handle(value: Local<Value>) -> Handle_2<JSObject> {
    let obj = Utils::open_handle_data(value.deref().cast());
    cast::<JSObject, Object, _, _>(obj)
}

pub unsafe fn get_field_value(obj: Tagged<JSObject>, property_index: i32) -> TaggedObject {
    let index = FieldIndex::for_property_index(obj.map(), property_index, Representation::tagged());
    obj.raw_fast_property_at(index).base
}

pub unsafe fn get_double_field_value(obj: Tagged<JSObject>, field_index: FieldIndex) -> f64 {
    let value = obj.raw_fast_property_at(field_index).base;
    if is_heap_number(value) {
        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(value).value()
    } else {
        Object::number_value_object(value)
    }
}

pub unsafe fn get_double_field_value_i32(obj: Tagged<JSObject>, property_index: i32) -> f64 {
    let index = FieldIndex::for_property_index(obj.map(), property_index, Representation::tagged());
    get_double_field_value(obj, index)
}

pub unsafe fn get_class_name(ret: Ptr<string>, class_index: i32) {
    rt::object!(os = ostringstream::construct());
    print_str(os.cast(), c"A".p()).shl_i32(class_index);
    os.str(ret);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest {
    pub base: TestWithNativeContext,
}

rt::derives!(InObjectSlackTrackingTest, base: TestWithNativeContext);

impl InObjectSlackTrackingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn v8_compile(&self, source: Ptr<i8>) -> Local<Script> {
        Ptr::to(&mut Script::compile(
            TestWithContext::v8_context(self),
            TestWithIsolate::new_string(self, source),
            Ptr::null(),
        ))
        .to_local_checked()
    }

    #[inline]
    pub unsafe fn run(&self, script: Local<Script>) -> Local<Value> {
        let mut result = Local::<Value>::new();
        if script.run(TestWithContext::v8_context(self)).to_local(result.p()) {
            return result;
        }
        Local::new()
    }

    #[inline]
    pub unsafe fn get_lexical(&self, name: Ptr<i8>) -> DirectHandle<JSFunction> {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let str_name =
            <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::from_value(name)));
        let script_contexts =
            <DirectHandle<ScriptContextTable>>::with_object(isolate.native_context().script_context_table(), isolate);
        let mut lookup_result = rt::room!(VariableLookupResult);
        if script_contexts.lookup(str_name, lookup_result.p()) {
            let script_context = <DirectHandle<Context>>::from_handle(handle::<_, Handle_2<Context>>(
                script_contexts.get(lookup_result.context_index),
                isolate,
            ));
            let result = Context::get_context(script_context, lookup_result.slot_index, isolate);
            return cast::<JSFunction, Object, _, _>(result);
        }
        DirectHandle::new()
    }

    #[inline]
    pub unsafe fn get_lexical_string(&self, name: Ptr<string>) -> DirectHandle<JSFunction> {
        self.get_lexical(name.c_str())
    }

    #[inline]
    pub unsafe fn run_i(&self, script: Local<Script>) -> Handle_2<JSObject> { open_handle(self.run(script)) }

    #[inline]
    pub unsafe fn compile_run_i(&self, script: Ptr<i8>) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.run_js_js_object(script))
    }

    #[inline]
    pub unsafe fn is_object_shrinkable(&self, obj: Tagged<JSObject>) -> bool {
        let filler_map =
            <DirectHandle<Map>>::from_handle(TestWithIsolate::i_isolate(self).factory().one_pointer_filler_map());
        let inobject_properties = obj.map().get_in_object_properties();
        let unused = obj.map().unused_property_fields();
        if unused == 0 {
            return false;
        }
        let packed_filler = MapWord::from_map(filler_map.deref()).ptr();
        for i in inobject_properties.wrapping_sub(unused)..inobject_properties {
            if packed_filler != get_field_value(obj, i).ptr() {
                return false;
            }
        }
        true
    }

    /// Creates class hierarchy of length matching the |hierarchy_desc| length and
    /// with the number of fields at i'th level equal to |hierarchy_desc[i]|.
    #[inline]
    pub unsafe fn create_class_hierarchy(&self, hierarchy_desc: Ptr<vector<i32, allocator<i32>>>) {
        rt::object!(os = ostringstream::construct());
        print_str(os.cast(), c"'use strict';\n\n".p());
        let n = hierarchy_desc.size() as i32;
        for cur_class in 0..n {
            print_str(os.cast(), c"class A".p()).shl_i32(cur_class);
            if cur_class > 0 {
                print_str(os.cast(), c" extends A".p()).shl_i32(cur_class - 1);
            }
            print_str(os.cast(), c" {\n  constructor(...args) {\n".p());
            if cur_class > 0 {
                print_str(os.cast(), c"    super(...args);\n".p());
            }
            let fields_count = *hierarchy_desc.index(cur_class as usize);
            for k in 0..fields_count {
                print_str(
                    print_str(
                        print_str(print_str(os.cast(), c"    this.f".p()).shl_i32(cur_class), c"_".p()).shl_i32(k),
                        c" = ".p(),
                    )
                    .shl_i32(k),
                    c";\n".p(),
                );
            }
            print_str(os.cast(), c"  }\n};\n\n".p());
        }
        rt::object!(string, t = os.str());
        self.run_js(t.c_str());
    }

    #[inline]
    pub unsafe fn get_new_object_script(&self, class_name: Ptr<string>) -> Local<Script> {
        rt::object!(os = ostringstream::construct());
        print_str(print_string(print_str(os.cast(), c"new ".p()), class_name), c"();".p());
        rt::object!(string, t = os.str());
        self.v8_compile(t.c_str())
    }

    /// Test that in-object slack tracking works as expected for first |n| classes
    /// in the hierarchy.
    /// This test works only for if the total property count is less than maximum
    /// in-object properties count.
    #[inline]
    pub unsafe fn test_class_hierarchy(&self, hierarchy_desc: Ptr<vector<i32, allocator<i32>>>, n: i32) {
        let mut fields_count: i32 = 0;
        for cur_class in 0..n {
            rt::object!(string, class_name = get_class_name(cur_class));
            let fields_count_at_current_level = *hierarchy_desc.index(cur_class as usize);
            fields_count = fields_count.wrapping_add(fields_count_at_current_level);
            // This test is not suitable for in-object properties count overflow case.
            let _cmp = fields_count < MAX_INOBJECT_PROPERTIES;
            rt::check!(_cmp, v8_fatal, c"fields_count < kMaxInobjectProperties");
            // Create |class_name| objects and check slack tracking.
            let new_script = self.get_new_object_script(class_name);
            let func = self.get_lexical_string(class_name);
            let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
            check!(func.has_initial_map(), c"func->has_initial_map()");
            let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
            // There must be at least some slack.
            check_lt!(
                fields_count,
                obj.map().get_in_object_properties(),
                c"fields_count < obj->map()->GetInObjectProperties()"
            );
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                initial_map.construction_counter(),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for i in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    initial_map.is_inobject_slack_tracking_in_progress(),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
                check_eq!(
                    initial_map.is_inobject_slack_tracking_in_progress(),
                    self.is_object_shrinkable(tmp.deref()),
                    c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
                );
                if !initial_map.is_inobject_slack_tracking_in_progress() {
                    // Turbofan can force completion of in-object slack tracking.
                    break;
                }
                check_eq!(
                    Map::SLACK_TRACKING_COUNTER_START - i - 1,
                    initial_map.construction_counter(),
                    c"Map::kSlackTrackingCounterStart - i - 1 == initial_map->construction_counter()"
                );
            }
            check!(
                !initial_map.is_inobject_slack_tracking_in_progress(),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
            // No slack left.
            check_eq!(
                fields_count,
                obj.map().get_in_object_properties(),
                c"fields_count == obj->map()->GetInObjectProperties()"
            );
        }
    }

    #[inline]
    pub unsafe fn test_subclass_chain(&self, hierarchy_desc: Ptr<vector<i32, allocator<i32>>>) {
        self.create_class_hierarchy(hierarchy_desc);
        self.test_class_hierarchy(hierarchy_desc, hierarchy_desc.size() as i32);
    }

    #[inline]
    pub unsafe fn check_expected_properties(&self, expected: i32, os: Ptr<ostringstream>) {
        let obj: DirectHandle<HeapObject> = {
            rt::object!(string, t = os.str());
            <DirectHandle<HeapObject>>::from_handle(self.run_js_heap_object(t.c_str()))
        };
        check_eq!(expected, obj.map().get_in_object_properties(), c"expected == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn test_subclass_builtin(
        &self,
        subclass_name: Ptr<i8>,
        instance_type: InstanceType,
        builtin_name: Ptr<i8>,
        ctor_arguments: Ptr<i8>,
        builtin_properties_count: i32,
    ) {
        {
            rt::object!(os = ostringstream::construct());
            print_str(print_str(print_str(print_str(print_str(os.cast(), c"'use strict';\nclass ".p()), subclass_name), c" extends ".p()), builtin_name), c" {\n  constructor(...args) {\n    super(...args);\n    this.a = 42;\n    this.d = 4.2;\n    this.o = this;\n  }\n};\n".p());
            rt::object!(string, t = os.str());
            self.run_js(t.c_str());
        }
        let func = self.get_lexical(subclass_name);
        // Zero instances were created so far.
        check!(!func.has_initial_map(), c"!func->has_initial_map()");
        let new_script: Local<Script> = {
            rt::object!(os = ostringstream::construct());
            print_str(
                print_str(
                    print_str(print_str(print_str(os.cast(), c"new ".p()), subclass_name), c"(".p()),
                    ctor_arguments,
                ),
                c");".p(),
            );
            rt::object!(string, t = os.str());
            self.v8_compile(t.c_str())
        };
        self.run_i(new_script);
        check!(func.has_initial_map(), c"func->has_initial_map()");
        let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
        check_eq!(instance_type, initial_map.instance_type(), c"instance_type == initial_map->instance_type()");
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
        // Two instances of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 2,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            builtin_properties_count.wrapping_add(5),
            obj.map().get_in_object_properties(),
            c"builtin_properties_count + 5 < obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), builtin_properties_count));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, builtin_properties_count + 0)");
        check_eq!(
            4.2,
            get_double_field_value_i32(obj.deref(), builtin_properties_count.wrapping_add(1)),
            c"4.2 == GetDoubleFieldValue(*obj, builtin_properties_count + 1)"
        );
        let _cmp = cmp_eq_impl_tagged_object(
            obj.deref(),
            get_field_value(obj.deref(), builtin_properties_count.wrapping_add(2)),
        );
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, builtin_properties_count + 2)");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
            check_eq!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !initial_map.is_inobject_slack_tracking_in_progress(),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(
            builtin_properties_count.wrapping_add(3),
            obj.map().get_in_object_properties(),
            c"builtin_properties_count + 3 == obj->map()->GetInObjectProperties()"
        );
        check_eq!(instance_type, obj.map().instance_type(), c"instance_type == obj->map()->instance_type()");
    }

    #[inline]
    pub unsafe fn test_js_object_basic(&self) {
        let source = c"function A() {  this.a = 42;  this.d = 4.2;  this.o = this;}".p();
        self.run_js(source);
        let func = TestWithIsolate::get_global(self, c"A".p());
        // Zero instances were created so far.
        check!(!func.has_initial_map(), c"!func->has_initial_map()");
        let new_a_script = self.v8_compile(c"new A();".p());
        let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
        check!(func.has_initial_map(), c"func->has_initial_map()");
        let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
        // One instance created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(5, obj.map().get_in_object_properties(), c"5 < obj->map()->GetInObjectProperties()");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        check_eq!(4.2, get_double_field_value_i32(obj.deref(), 1), c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several objects to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
            check_eq!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !initial_map.is_inobject_slack_tracking_in_progress(),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(3, obj.map().get_in_object_properties(), c"3 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn test_js_object_complex(&self) {
        let source = c"function A(n) {  if (n > 0) this.a = 42;  if (n > 1) this.d = 4.2;  if (n > 2) this.o1 = this;  if (n > 3) this.o2 = this;  if (n > 4) this.o3 = this;  if (n > 5) this.o4 = this;}".p();
        self.run_js(source);
        let func = TestWithIsolate::get_global(self, c"A".p());
        // Zero instances were created so far.
        check!(!func.has_initial_map(), c"!func->has_initial_map()");
        let mut obj1 = self.compile_run_i(c"new A(1);".p());
        let mut obj3 = self.compile_run_i(c"new A(3);".p());
        let mut obj5 = self.compile_run_i(c"new A(5);".p());
        check!(func.has_initial_map(), c"func->has_initial_map()");
        let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
        // Three instances created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 3,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 3 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(5, obj3.map().get_in_object_properties(), c"5 < obj3->map()->GetInObjectProperties()");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj3.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj3, 0)");
        check_eq!(4.2, get_double_field_value_i32(obj3.deref(), 1), c"4.2 == GetDoubleFieldValue(*obj3, 1)");
        let _cmp = cmp_eq_impl_tagged_object(obj3.deref(), get_field_value(obj3.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj3 == GetFieldValue(*obj3, 2)");
        check!(self.is_object_shrinkable(obj1.deref()), c"IsObjectShrinkable(*obj1)");
        check!(self.is_object_shrinkable(obj3.deref()), c"IsObjectShrinkable(*obj3)");
        check!(self.is_object_shrinkable(obj5.deref()), c"IsObjectShrinkable(*obj5)");
        // Create several objects to complete the tracking.
        for _ in 3..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            self.run_js(c"new A(3);".p());
        }
        check!(
            !initial_map.is_inobject_slack_tracking_in_progress(),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // obj1 and obj2 stays shrinkable because we don't clear unused fields.
        check!(self.is_object_shrinkable(obj1.deref()), c"IsObjectShrinkable(*obj1)");
        check!(self.is_object_shrinkable(obj3.deref()), c"IsObjectShrinkable(*obj3)");
        check!(!self.is_object_shrinkable(obj5.deref()), c"!IsObjectShrinkable(*obj5)");
        check_eq!(5, obj1.map().get_in_object_properties(), c"5 == obj1->map()->GetInObjectProperties()");
        check_eq!(4, obj1.map().unused_property_fields(), c"4 == obj1->map()->UnusedPropertyFields()");
        check_eq!(5, obj3.map().get_in_object_properties(), c"5 == obj3->map()->GetInObjectProperties()");
        check_eq!(2, obj3.map().unused_property_fields(), c"2 == obj3->map()->UnusedPropertyFields()");
        check_eq!(5, obj5.map().get_in_object_properties(), c"5 == obj5->map()->GetInObjectProperties()");
        check_eq!(0, obj5.map().unused_property_fields(), c"0 == obj5->map()->UnusedPropertyFields()");
        // Since slack tracking is complete, the new objects should not be
        // shrinkable.
        obj1 = self.compile_run_i(c"new A(1);".p());
        obj3 = self.compile_run_i(c"new A(3);".p());
        obj5 = self.compile_run_i(c"new A(5);".p());
        check!(!self.is_object_shrinkable(obj1.deref()), c"!IsObjectShrinkable(*obj1)");
        check!(!self.is_object_shrinkable(obj3.deref()), c"!IsObjectShrinkable(*obj3)");
        check!(!self.is_object_shrinkable(obj5.deref()), c"!IsObjectShrinkable(*obj5)");
    }

    #[inline]
    pub unsafe fn test_js_generator_object_basic(&self) {
        let source = c"function* A() {  var i = 0;  while(true) {    yield i++;  }};function CreateGenerator() {  var o = A();  o.a = 42;  o.d = 4.2;  o.o = o;  return o;}".p();
        self.run_js(source);
        let func = TestWithIsolate::get_global(self, c"A".p());
        // Zero instances were created so far.
        check!(!func.has_initial_map(), c"!func->has_initial_map()");
        let new_a_script = self.v8_compile(c"CreateGenerator();".p());
        let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
        check!(func.has_initial_map(), c"func->has_initial_map()");
        let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
        // One instance created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(5, obj.map().get_in_object_properties(), c"5 < obj->map()->GetInObjectProperties()");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        check_eq!(4.2, get_double_field_value_i32(obj.deref(), 1), c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several objects to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
            check_eq!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !initial_map.is_inobject_slack_tracking_in_progress(),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(3, obj.map().get_in_object_properties(), c"3 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn test_subclass_basic_no_base_class_instances(&self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we never create base class instances.

        let source = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".p();
        self.run_js(source);
        let a_func = self.get_lexical(c"A".p());
        let b_func = self.get_lexical(c"B".p());
        // Zero instances were created so far.
        check!(!a_func.has_initial_map(), c"!a_func->has_initial_map()");
        check!(!b_func.has_initial_map(), c"!b_func->has_initial_map()");
        let new_b_script = self.v8_compile(c"new B();".p());
        let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_b_script));
        check!(a_func.has_initial_map(), c"a_func->has_initial_map()");
        let a_initial_map = <DirectHandle<Map>>::with_object(a_func.initial_map(), TestWithIsolate::i_isolate(self));
        check!(b_func.has_initial_map(), c"b_func->has_initial_map()");
        let b_initial_map = <DirectHandle<Map>>::with_object(b_func.initial_map(), TestWithIsolate::i_isolate(self));
        // Zero instances of A created.
        let _cmp = Map::SLACK_TRACKING_COUNTER_START == a_initial_map.construction_counter();
        rt::check!(_cmp, v8_fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        check!(
            a_initial_map.is_inobject_slack_tracking_in_progress(),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of B created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            b_initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()"
        );
        check!(
            b_initial_map.is_inobject_slack_tracking_in_progress(),
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(10, obj.map().get_in_object_properties(), c"10 < obj->map()->GetInObjectProperties()");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        check_eq!(4.2, get_double_field_value_i32(obj.deref(), 1), c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(142), get_field_value(obj.deref(), 3));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(142) == GetFieldValue(*obj, 3)");
        check_eq!(14.2, get_double_field_value_i32(obj.deref(), 4), c"14.2 == GetDoubleFieldValue(*obj, 4)");
        let _cmp = cmp_eq_impl_tagged_object(obj.deref(), get_field_value(obj.deref(), 5));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 5)");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                b_initial_map.is_inobject_slack_tracking_in_progress(),
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_b_script));
            check_eq!(
                b_initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !b_initial_map.is_inobject_slack_tracking_in_progress(),
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
        // Zero instances of A created.
        let _cmp = Map::SLACK_TRACKING_COUNTER_START == a_initial_map.construction_counter();
        rt::check!(_cmp, v8_fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        check!(
            a_initial_map.is_inobject_slack_tracking_in_progress(),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // No slack left.
        check_eq!(6, obj.map().get_in_object_properties(), c"6 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn test_subclass_basic(&self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we first create enough base class instances to complete
        // the slack tracking and then proceed creating subclass instances.

        let source = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".p();
        self.run_js(source);
        let a_func = self.get_lexical(c"A".p());
        let b_func = self.get_lexical(c"B".p());
        // Zero instances were created so far.
        check!(!a_func.has_initial_map(), c"!a_func->has_initial_map()");
        check!(!b_func.has_initial_map(), c"!b_func->has_initial_map()");
        let new_a_script = self.v8_compile(c"new A();".p());
        let new_b_script = self.v8_compile(c"new B();".p());
        let a_obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
        let b_obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_b_script));
        check!(a_func.has_initial_map(), c"a_func->has_initial_map()");
        let a_initial_map = <DirectHandle<Map>>::with_object(a_func.initial_map(), TestWithIsolate::i_isolate(self));
        check!(b_func.has_initial_map(), c"b_func->has_initial_map()");
        let b_initial_map = <DirectHandle<Map>>::with_object(b_func.initial_map(), TestWithIsolate::i_isolate(self));
        // One instance of a base class created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            a_initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == a_initial_map->construction_counter()"
        );
        check!(
            a_initial_map.is_inobject_slack_tracking_in_progress(),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            b_initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()"
        );
        check!(
            b_initial_map.is_inobject_slack_tracking_in_progress(),
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create several base class instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                a_initial_map.is_inobject_slack_tracking_in_progress(),
                c"a_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_a_script));
            check_eq!(
                a_initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"a_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !a_initial_map.is_inobject_slack_tracking_in_progress(),
            c"!a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(a_obj.deref()), c"!IsObjectShrinkable(*a_obj)");
        // No slack left.
        check_eq!(3, a_obj.map().get_in_object_properties(), c"3 == a_obj->map()->GetInObjectProperties()");
        // There must be at least some slack.
        check_lt!(10, b_obj.map().get_in_object_properties(), c"10 < b_obj->map()->GetInObjectProperties()");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(b_obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*b_obj, 0)");
        check_eq!(4.2, get_double_field_value_i32(b_obj.deref(), 1), c"4.2 == GetDoubleFieldValue(*b_obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object(b_obj.deref(), get_field_value(b_obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*b_obj == GetFieldValue(*b_obj, 2)");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(142), get_field_value(b_obj.deref(), 3));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(142) == GetFieldValue(*b_obj, 3)");
        check_eq!(14.2, get_double_field_value_i32(b_obj.deref(), 4), c"14.2 == GetDoubleFieldValue(*b_obj, 4)");
        let _cmp = cmp_eq_impl_tagged_object(b_obj.deref(), get_field_value(b_obj.deref(), 5));
        rt::check!(_cmp, v8_fatal, c"*b_obj == GetFieldValue(*b_obj, 5)");
        check!(self.is_object_shrinkable(b_obj.deref()), c"IsObjectShrinkable(*b_obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                b_initial_map.is_inobject_slack_tracking_in_progress(),
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_b_script));
            check_eq!(
                b_initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !b_initial_map.is_inobject_slack_tracking_in_progress(),
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(b_obj.deref()), c"!IsObjectShrinkable(*b_obj)");
        // No slack left.
        check_eq!(6, b_obj.map().get_in_object_properties(), c"6 == b_obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn test_subclass_object_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_OBJECT_TYPE, c"Object".p(), c"true".p(), 0);
        self.test_subclass_builtin(c"A2".p(), instance_types::JS_OBJECT_TYPE, c"Object".p(), c"42".p(), 0);
        self.test_subclass_builtin(c"A3".p(), instance_types::JS_OBJECT_TYPE, c"Object".p(), c"'some string'".p(), 0);
    }

    #[inline]
    pub unsafe fn test_subclass_function_builtin(&self) {
        self.test_subclass_builtin(
            c"A1".p(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".p(),
            c"'return 153;'".p(),
            0,
        );
        self.test_subclass_builtin(
            c"A2".p(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".p(),
            c"'this.a = 44;'".p(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_boolean_builtin(&self) {
        self.test_subclass_builtin(
            c"A1".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".p(),
            c"true".p(),
            0,
        );
        self.test_subclass_builtin(
            c"A2".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".p(),
            c"false".p(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_error_builtin(&self) {
        let first_field: i32 = 3;
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_ERROR_TYPE, c"Error".p(), c"'err'".p(), first_field);
        self.test_subclass_builtin(
            c"A2".p(),
            instance_types::JS_ERROR_TYPE,
            c"EvalError".p(),
            c"'err'".p(),
            first_field,
        );
        self.test_subclass_builtin(
            c"A3".p(),
            instance_types::JS_ERROR_TYPE,
            c"RangeError".p(),
            c"'err'".p(),
            first_field,
        );
        self.test_subclass_builtin(
            c"A4".p(),
            instance_types::JS_ERROR_TYPE,
            c"ReferenceError".p(),
            c"'err'".p(),
            first_field,
        );
        self.test_subclass_builtin(
            c"A5".p(),
            instance_types::JS_ERROR_TYPE,
            c"SyntaxError".p(),
            c"'err'".p(),
            first_field,
        );
        self.test_subclass_builtin(
            c"A6".p(),
            instance_types::JS_ERROR_TYPE,
            c"TypeError".p(),
            c"'err'".p(),
            first_field,
        );
        self.test_subclass_builtin(
            c"A7".p(),
            instance_types::JS_ERROR_TYPE,
            c"URIError".p(),
            c"'err'".p(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_number_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_PRIMITIVE_WRAPPER_TYPE, c"Number".p(), c"42".p(), 0);
        self.test_subclass_builtin(c"A2".p(), instance_types::JS_PRIMITIVE_WRAPPER_TYPE, c"Number".p(), c"4.2".p(), 0);
    }

    #[inline]
    pub unsafe fn test_subclass_date_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_DATE_TYPE, c"Date".p(), c"123456789".p(), 0);
    }

    #[inline]
    pub unsafe fn test_subclass_string_builtin(&self) {
        self.test_subclass_builtin(
            c"A1".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".p(),
            c"'some string'".p(),
            0,
        );
        self.test_subclass_builtin(
            c"A2".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_regexp_builtin(&self) {
        let first_field: i32 = 1;
        self.test_subclass_builtin(
            c"A1".p(),
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp".p(),
            c"'o(..)h', 'g'".p(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_array_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_ARRAY_TYPE, c"Array".p(), c"42".p(), 0);
    }

    #[inline]
    pub unsafe fn test_subclass_typed_array_builtin(&self) {
        self.test_subclass_builtin(c"AUint8".p(), instance_types::JS_TYPED_ARRAY_TYPE, c"Uint8Array".p(), c"42".p(), 0);
        self.test_subclass_builtin(c"AInt8".p(), instance_types::JS_TYPED_ARRAY_TYPE, c"Int8Array".p(), c"42".p(), 0);
        self.test_subclass_builtin(
            c"AUint16".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint16Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(c"AInt16".p(), instance_types::JS_TYPED_ARRAY_TYPE, c"Int16Array".p(), c"42".p(), 0);
        self.test_subclass_builtin(
            c"AUint32".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint32Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(c"AInt32".p(), instance_types::JS_TYPED_ARRAY_TYPE, c"Int32Array".p(), c"42".p(), 0);
        self.test_subclass_builtin(
            c"ABigUint64".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigUint64Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(
            c"ABigInt64".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigInt64Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(
            c"AUint8Clamped".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint8ClampedArray".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(
            c"AFloat32".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float32Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(
            c"AFloat64".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float64Array".p(),
            c"42".p(),
            0,
        );
        self.test_subclass_builtin(
            c"AFloat16".p(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float16Array".p(),
            c"42".p(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_collection_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_SET_TYPE, c"Set".p(), Ptr::new(rt::EMPTY.as_ptr()), 0);
        self.test_subclass_builtin(c"A2".p(), instance_types::JS_MAP_TYPE, c"Map".p(), Ptr::new(rt::EMPTY.as_ptr()), 0);
        self.test_subclass_builtin(
            c"A3".p(),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            0,
        );
        self.test_subclass_builtin(
            c"A4".p(),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_array_buffer_builtin(&self) {
        self.test_subclass_builtin(c"A1".p(), instance_types::JS_ARRAY_BUFFER_TYPE, c"ArrayBuffer".p(), c"42".p(), 0);
        self.test_subclass_builtin(
            c"A2".p(),
            instance_types::JS_DATA_VIEW_TYPE,
            c"DataView".p(),
            c"new ArrayBuffer(42)".p(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_promise_builtin(&self) {
        self.test_subclass_builtin(
            c"A1".p(),
            instance_types::JS_PROMISE_TYPE,
            c"Promise".p(),
            c"function(resolve, reject) { resolve('ok'); }".p(),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_VTABLE: rt::Const<(rt::VTable<InObjectSlackTrackingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InObjectSlackTrackingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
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
pub struct InObjectSlackTrackingTestJSObjectBasicTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSObjectBasicTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSObjectBasicTest {
    pub unsafe fn test_body(&self) { self.test_js_object_basic(); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 724)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 724), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 724), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSObjectBasicTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectBasicTest>::new_in_object_slack_tracking_test_js_object_basic_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSObjectBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectBasicTestVtable {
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
pub struct InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_js_object_basic();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectBasicNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 726)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 726), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 726), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSObjectBasicNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest>::new_in_object_slack_tracking_test_js_object_basic_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestJSObjectComplexTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSObjectComplexTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSObjectComplexTest {
    pub unsafe fn test_body(&self) { self.test_js_object_complex(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_complex_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectComplex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 732)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 732), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 732), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSObjectComplexTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectComplexTest>::new_in_object_slack_tracking_test_js_object_complex_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSObjectComplexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectComplexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectComplexTestVtable {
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
pub struct InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_js_object_complex();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_complex_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectComplexNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 734)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 734), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 734), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSObjectComplexNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest>::new_in_object_slack_tracking_test_js_object_complex_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSGeneratorObjectBasicTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    pub unsafe fn test_body(&self) { self.test_js_generator_object_basic(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_generator_object_basic_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGeneratorObjectBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 740)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 740), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 740), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSGeneratorObjectBasicTest>::new_in_object_slack_tracking_test_js_generator_object_basic_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable {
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
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_js_generator_object_basic();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_generator_object_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGeneratorObjectBasicNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 744)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 744), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 744), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest>::new_in_object_slack_tracking_test_js_generator_object_basic_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    pub unsafe fn test_body(&self) { self.test_subclass_basic_no_base_class_instances(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBasicNoBaseClassInstances".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 750)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 750), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 750), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest>::new_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_basic_no_base_class_instances();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_no_inline_new_test_test_info()
{
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBasicNoBaseClassInstancesNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 755)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 755), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 755), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_VTABLE: rt::Const<
    (rt::VTable<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBasicTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBasicTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBasicTest {
    pub unsafe fn test_body(&self) { self.test_subclass_basic(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 761)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 761), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 761), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBasicTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicTest>::new_in_object_slack_tracking_test_subclass_basic_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBasicNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_basic();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBasicNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 763)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 763), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 763), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBasicNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_basic_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassesTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassesTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        hierarchy_desc.push_back_move(50);
        hierarchy_desc.push_back_move(128);
        self.test_subclass_chain(hierarchy_desc.p());
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclasses_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Subclasses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 769)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 769), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 769), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassesTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassesTest>::new_in_object_slack_tracking_test_subclasses_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassesTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassesTestVtable {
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
pub struct InObjectSlackTrackingTestLongSubclassChain1Test {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestLongSubclassChain1Test, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestLongSubclassChain1Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        for i in 0..7i32 {
            hierarchy_desc.push_back_move(i * 10);
        }
        self.test_subclass_chain(hierarchy_desc.p());
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain1_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"LongSubclassChain1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 776)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 776), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 776), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestLongSubclassChain1Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain1Test>::new_in_object_slack_tracking_test_long_subclass_chain1_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestLongSubclassChain1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain1TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain1TestVtable {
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
pub struct InObjectSlackTrackingTestLongSubclassChain2Test {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestLongSubclassChain2Test, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestLongSubclassChain2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        hierarchy_desc.push_back_move(10);
        for _ in 0..42i32 {
            hierarchy_desc.push_back_move(0);
        }
        hierarchy_desc.push_back_move(230);
        self.test_subclass_chain(hierarchy_desc.p());
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain2_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"LongSubclassChain2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 784)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 784), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 784), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestLongSubclassChain2Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain2Test>::new_in_object_slack_tracking_test_long_subclass_chain2_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestLongSubclassChain2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain2TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain2TestVtable {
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
pub struct InObjectSlackTrackingTestLongSubclassChain3Test {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestLongSubclassChain3Test, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestLongSubclassChain3Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        for _ in 0..42i32 {
            hierarchy_desc.push_back_move(5);
        }
        self.test_subclass_chain(hierarchy_desc.p());
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain3_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"LongSubclassChain3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 794), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestLongSubclassChain3Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain3Test>::new_in_object_slack_tracking_test_long_subclass_chain3_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestLongSubclassChain3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain3TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain3TestVtable {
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
pub struct InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        let no_overflow_count: i32 = 5;
        for _ in 0..no_overflow_count {
            hierarchy_desc.push_back_move(50);
        }
        // In this class we are going to have properties in the backing store.
        hierarchy_desc.push_back_move(100);
        self.create_class_hierarchy(hierarchy_desc.p());
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = no_overflow_count;
            rt::object!(string, class_name = get_class_name(cur_class));
            // Create |class_name| objects and check slack tracking.
            let new_script = self.get_new_object_script(class_name);
            let func = self.get_lexical_string(class_name);
            let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
            check!(func.has_initial_map(), c"func->has_initial_map()");
            let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
            // There must be no slack left.
            let _cmp = JSObject::MAX_INSTANCE_SIZE == obj.map().instance_size();
            rt::check!(_cmp, v8_fatal, c"JSObject::kMaxInstanceSize == obj->map()->instance_size()");
            let _cmp = MAX_INOBJECT_PROPERTIES == obj.map().get_in_object_properties();
            rt::check!(_cmp, v8_fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                initial_map.construction_counter(),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    initial_map.is_inobject_slack_tracking_in_progress(),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
                check!(!self.is_object_shrinkable(tmp.deref()), c"!IsObjectShrinkable(*tmp)");
            }
            check!(
                !initial_map.is_inobject_slack_tracking_in_progress(),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
            // No slack left.
            let _cmp = MAX_INOBJECT_PROPERTIES == obj.map().get_in_object_properties();
            rt::check!(_cmp, v8_fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
        }
        // The other classes in the hierarchy are not affected.
        self.test_class_hierarchy(hierarchy_desc.p(), no_overflow_count);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_inobject_propeties_count_overflow_in_subclass_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InobjectPropetiesCountOverflowInSubclass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 802)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 802), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 802), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest>(TestFactoryImpl::<InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest>::new_in_object_slack_tracking_test_inobject_propeties_count_overflow_in_subclass_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable {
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
pub struct InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(os = ostringstream::construct());
        // An index key does not require space in the property backing store.
        // Allocate for non-index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os.cast(), c"(function() {\n  function f() {\n    var o = {\n      '-1': 42,\n      1: 42,\n      '2': 42\n    };\n    return o;\n  }\n\n  return f();\n} )();".p());
        self.check_expected_properties(1, os);
        // Avoid over-/under-allocation for computed property names.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os.cast(), c"(function() {\n  'use strict';\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      '4': 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".p());
        self.check_expected_properties(1, os);
        // Conversion to index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os.cast(), c"(function() {\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      get 12() {}\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".p());
        self.check_expected_properties(1, os);
        print_str(
            os.cast(),
            c"(function() {\n  function f() {\n    var o = {};\n    return o;\n  }\n\n  return f();\n} )();".p(),
        );
        // Empty objects have slack for 4 properties.
        self.check_expected_properties(4, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Allocate for constant property.
        print_str(os.cast(), c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      b: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".p());
        self.check_expected_properties(3, os);
        // Allocate for constant property.
        // Do not allocate for __proto__.
        // Allocate for property with computed name.
        print_str(os.cast(), c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      __proto__: 42,\n      [x]: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".p());
        // __proto__ is not allocated in the backing store.
        self.check_expected_properties(2, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Do not allocate for __proto__.
        print_str(os.cast(), c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      __proto__: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".p());
        self.check_expected_properties(2, os);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_object_literal_property_backing_store_size_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteralPropertyBackingStoreSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 854)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 854), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 854), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest>(TestFactoryImpl::<InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest>::new_in_object_slack_tracking_test_object_literal_property_backing_store_size_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable {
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
pub struct InObjectSlackTrackingTestSlowModeSubclassTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSlowModeSubclassTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSlowModeSubclassTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_concurrent_allocation.to_value() {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        let no_overflow_count: i32 = 5;
        for _ in 0..no_overflow_count {
            hierarchy_desc.push_back_move(50);
        }
        // This class should go dictionary mode.
        hierarchy_desc.push_back_move(1000);
        self.create_class_hierarchy(hierarchy_desc.p());
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = no_overflow_count;
            rt::object!(string, class_name = get_class_name(cur_class));
            // Create |class_name| objects and check slack tracking.
            let new_script = self.get_new_object_script(class_name);
            let func = self.get_lexical_string(class_name);
            let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
            check!(func.has_initial_map(), c"func->has_initial_map()");
            let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
            // Object should go dictionary mode.
            let _cmp = JSObject::HEADER_SIZE == obj.map().instance_size();
            rt::check!(_cmp, v8_fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            check!(obj.map().is_dictionary_map(), c"obj->map()->is_dictionary_map()");
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                initial_map.construction_counter(),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    initial_map.is_inobject_slack_tracking_in_progress(),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
                check!(!self.is_object_shrinkable(tmp.deref()), c"!IsObjectShrinkable(*tmp)");
            }
            check!(
                !initial_map.is_inobject_slack_tracking_in_progress(),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
            // Object should stay in dictionary mode.
            let _cmp = JSObject::HEADER_SIZE == obj.map().instance_size();
            rt::check!(_cmp, v8_fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            check!(obj.map().is_dictionary_map(), c"obj->map()->is_dictionary_map()");
        }
        // The other classes in the hierarchy are not affected.
        self.test_class_hierarchy(hierarchy_desc.p(), no_overflow_count);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_slow_mode_subclass_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SlowModeSubclass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 972)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 972), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 972), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSlowModeSubclassTest>(TestFactoryImpl::<InObjectSlackTrackingTestSlowModeSubclassTest>::new_in_object_slack_tracking_test_slow_mode_subclass_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSlowModeSubclassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSlowModeSubclassTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSlowModeSubclassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSlowModeSubclassTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassObjectBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_object_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_object_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassObjectBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1027)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1027), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1027), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassObjectBuiltinTest>::new_in_object_slack_tracking_test_subclass_object_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_object_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_object_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassObjectBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1031)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1031), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1031), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_object_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassFunctionBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_function_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_function_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassFunctionBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1037)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1037), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1037), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassFunctionBuiltinTest>::new_in_object_slack_tracking_test_subclass_function_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_function_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_function_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassFunctionBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1041)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1041), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_function_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBooleanBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_boolean_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_boolean_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBooleanBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1047)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1047), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1047), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBooleanBuiltinTest>::new_in_object_slack_tracking_test_subclass_boolean_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_boolean_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_boolean_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassBooleanBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1051)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1051), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1051), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_boolean_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassErrorBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_error_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_error_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassErrorBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1057)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1057), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1057), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassErrorBuiltinTest>::new_in_object_slack_tracking_test_subclass_error_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_error_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_error_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassErrorBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1061)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1061), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1061), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_error_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassNumberBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_number_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_number_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassNumberBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1067)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1067), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1067), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassNumberBuiltinTest>::new_in_object_slack_tracking_test_subclass_number_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_number_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_number_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassNumberBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1071)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1071), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1071), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_number_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassDateBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassDateBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassDateBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_date_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_date_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassDateBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1077)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1077), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1077), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassDateBuiltinTest>::new_in_object_slack_tracking_test_subclass_date_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassDateBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassDateBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassDateBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_date_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_date_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassDateBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1081)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1081), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1081), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_date_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassStringBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassStringBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassStringBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_string_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_string_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassStringBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1087)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1087), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1087), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassStringBuiltinTest>::new_in_object_slack_tracking_test_subclass_string_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassStringBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassStringBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassStringBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_string_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_string_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassStringBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1091)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1091), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1091), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_string_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassRegExpBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_regexp_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_regexp_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassRegExpBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1097)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1097), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1097), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassRegExpBuiltinTest>::new_in_object_slack_tracking_test_subclass_regexp_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_regexp_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_regexp_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassRegExpBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1101)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1101), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_regexp_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassArrayBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_array_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassArrayBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1107)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1107), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBuiltinTest>::new_in_object_slack_tracking_test_subclass_array_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_array_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassArrayBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1111)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1111), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_array_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_typed_array_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_typed_array_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassTypedArrayBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1117)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1117), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest>::new_in_object_slack_tracking_test_subclass_typed_array_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_typed_array_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_typed_array_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassTypedArrayBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1121)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1121), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_typed_array_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassCollectionBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_collection_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_collection_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassCollectionBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1127)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1127), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassCollectionBuiltinTest>::new_in_object_slack_tracking_test_subclass_collection_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_collection_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_collection_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassCollectionBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1131)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1131), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_collection_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_array_buffer_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_buffer_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassArrayBufferBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1137)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1137), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1137), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest>::new_in_object_slack_tracking_test_subclass_array_buffer_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_array_buffer_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_buffer_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassArrayBufferBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1141)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1141), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_array_buffer_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassPromiseBuiltinTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    pub unsafe fn test_body(&self) { self.test_subclass_promise_builtin(); }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_promise_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassPromiseBuiltin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1147)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1147), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassPromiseBuiltinTest>::new_in_object_slack_tracking_test_subclass_promise_builtin_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(V8_FLAGS.p().inline_new.p(), false));
        TestWithIsolate::i_isolate(self).heap_mut().disable_inline_allocation();
        self.test_subclass_promise_builtin();
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_promise_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassPromiseBuiltinNoInlineNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1151)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1151), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_promise_builtin_no_inline_new_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable {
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
pub struct InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"Object.setPrototypeOf(B, A);\nfunction A() {\n  this.a0 = 0;\n  this.a1 = 1;\n  this.a2 = 1;\n  this.a3 = 1;\n  this.a4 = 1;\n  this.a5 = 1;\n  this.a6 = 1;\n  this.a7 = 1;\n  this.a8 = 1;\n  this.a9 = 1;\n  this.a10 = 1;\n  this.a11 = 1;\n  this.a12 = 1;\n  this.a13 = 1;\n  this.a14 = 1;\n  this.a15 = 1;\n  this.a16 = 1;\n  this.a17 = 1;\n  this.a18 = 1;\n  this.a19 = 1;\n};\nfunction B() {\n  A.call(this);\n  this.b = 1;\n};\n".p());
        let func = TestWithIsolate::get_global(self, c"B".p());
        // Zero instances have been created so far.
        check!(!func.has_initial_map(), c"!func->has_initial_map()");
        let new_script = self.v8_compile(c"new B()".p());
        self.run_i(new_script);
        check!(func.has_initial_map(), c"func->has_initial_map()");
        let initial_map = <DirectHandle<Map>>::with_object(func.initial_map(), TestWithIsolate::i_isolate(self));
        check_eq!(
            instance_types::JS_OBJECT_TYPE,
            initial_map.instance_type(),
            c"JS_OBJECT_TYPE == initial_map->instance_type()"
        );
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
        // Two instances of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 2,
            initial_map.construction_counter(),
            c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()"
        );
        check!(
            initial_map.is_inobject_slack_tracking_in_progress(),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = <DirectHandle<JSObject>>::from_handle(self.run_i(new_script));
            check_eq!(
                initial_map.is_inobject_slack_tracking_in_progress(),
                self.is_object_shrinkable(tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !initial_map.is_inobject_slack_tracking_in_progress(),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!self.is_object_shrinkable(obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(21, obj.map().get_in_object_properties(), c"21 == obj->map()->GetInObjectProperties()");
        check_eq!(
            instance_types::JS_OBJECT_TYPE,
            obj.map().instance_type(),
            c"JS_OBJECT_TYPE == obj->map()->instance_type()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_transpiled_class_hierarchy_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassTranspiledClassHierarchy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1157)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1157), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1157), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest>::new_in_object_slack_tracking_test_subclass_transpiled_class_hierarchy_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable {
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
pub struct InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestRegress8853ClassConstructorTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    pub unsafe fn test_body(&self) {
        // For classes without any this.prop assignments in their
        // constructors we start out with 10 inobject properties.
        let mut obj = self.compile_run_i(c"new (class {});\n".p());
        check!(obj.map().is_inobject_slack_tracking_in_progress(), c"obj->map()->IsInobjectSlackTrackingInProgress()");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        check_eq!(10, obj.map().get_in_object_properties(), c"10 == obj->map()->GetInObjectProperties()");
        // For classes with N explicit this.prop assignments in their
        // constructors we start out with N+8 inobject properties.
        obj = self.compile_run_i(
            c"new (class {\n  constructor() {\n    this.x = 1;\n    this.y = 2;\n    this.z = 3;\n  }\n});\n".p(),
        );
        check!(obj.map().is_inobject_slack_tracking_in_progress(), c"obj->map()->IsInobjectSlackTrackingInProgress()");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        check_eq!(3 + 8, obj.map().get_in_object_properties(), c"3 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_class_constructor_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress8853_ClassConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1231)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1231), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestRegress8853ClassConstructorTest>(TestFactoryImpl::<InObjectSlackTrackingTestRegress8853ClassConstructorTest>::new_in_object_slack_tracking_test_regress8853_class_constructor_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable {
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
pub struct InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestRegress8853ClassHierarchyTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    pub unsafe fn test_body(&self) {
        // For class hierarchies without any this.prop assignments in their
        // constructors we reserve 2 inobject properties per constructor plus
        // 8 inobject properties slack on top.
        rt::scoped!(string, base = string::with_value(c"(class {})".p(), rt::zeroed!(allocator<i8>)));
        for i in 1..10i32 {
            let mut script = rt::room!(string);
            {
                rt::object!(string, t = add_str_copy(c"new ".p(), base.p()));
                add_string(script.p(), t, c";\n".p());
            }
            let _script = rt::guard(script.p());
            let obj = self.compile_run_i(script.c_str());
            check!(
                obj.map().is_inobject_slack_tracking_in_progress(),
                c"obj->map()->IsInobjectSlackTrackingInProgress()"
            );
            check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
            check_eq!(
                8 + 2 * i,
                obj.map().get_in_object_properties(),
                c"8 + 2 * i == obj->map()->GetInObjectProperties()"
            );
            rt::object!(string, t = add_str_copy(c"(class extends ".p(), base.p()));
            rt::object!(string, t_2 = add_string(t, c" {})".p()));
            base.assign_move(t_2);
        }
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_class_hierarchy_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress8853_ClassHierarchy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1254)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1254), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestRegress8853ClassHierarchyTest>(TestFactoryImpl::<InObjectSlackTrackingTestRegress8853ClassHierarchyTest>::new_in_object_slack_tracking_test_regress8853_class_hierarchy_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable {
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
pub struct InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestRegress8853FunctionConstructorTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    pub unsafe fn test_body(&self) {
        // For constructor functions without any this.prop assignments in
        // them we start out with 10 inobject properties.
        let mut obj = self.compile_run_i(c"new (function() {});\n".p());
        check!(obj.map().is_inobject_slack_tracking_in_progress(), c"obj->map()->IsInobjectSlackTrackingInProgress()");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        check_eq!(10, obj.map().get_in_object_properties(), c"10 == obj->map()->GetInObjectProperties()");
        // For constructor functions with N explicit this.prop assignments
        // in them we start out with N+8 inobject properties.
        obj = self.compile_run_i(c"new (function() {\n  this.a = 1;\n  this.b = 2;\n  this.c = 3;\n  this.d = 3;\n  this.c = 3;\n  this.f = 3;\n});\n".p());
        check!(obj.map().is_inobject_slack_tracking_in_progress(), c"obj->map()->IsInobjectSlackTrackingInProgress()");
        check!(self.is_object_shrinkable(obj.deref()), c"IsObjectShrinkable(*obj)");
        check_eq!(6 + 8, obj.map().get_in_object_properties(), c"6 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_function_constructor_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress8853_FunctionConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1269)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1269), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1269), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestRegress8853FunctionConstructorTest>(TestFactoryImpl::<InObjectSlackTrackingTestRegress8853FunctionConstructorTest>::new_in_object_slack_tracking_test_regress8853_function_constructor_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable {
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
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    pub unsafe fn test_body(&self) {
        let obj = self.compile_run_i(c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".p());
        check_eq!(11 + 8, obj.map().get_in_object_properties(), c"11 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_lazy_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstanceFieldsArePropertiesDefaultConstructorLazy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1294)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1294), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_lazy_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable {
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
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    pub unsafe fn test_body(&self) {
        let obj = self.compile_run_i(c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".p());
        check_eq!(21 + 8, obj.map().get_in_object_properties(), c"21 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_lazy_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstanceFieldsArePropertiesFieldsAndConstructorLazy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1313)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1313), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1313), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_lazy_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable {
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
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_lazy = FlagScope::<bool>::construct(V8_FLAGS.p().lazy.p(), false));
        let obj = self.compile_run_i(c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".p());
        check_eq!(11 + 8, obj.map().get_in_object_properties(), c"11 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_eager_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstanceFieldsArePropertiesDefaultConstructorEager".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1344)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1344), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1344), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_eager_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable {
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
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    pub base: InObjectSlackTrackingTest,
}

rt::derives!(InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest, base: InObjectSlackTrackingTest);

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_lazy = FlagScope::<bool>::construct(V8_FLAGS.p().lazy.p(), false));
        let obj = self.compile_run_i(c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".p());
        check_eq!(21 + 8, obj.map().get_in_object_properties(), c"21 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_eager_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InObjectSlackTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstanceFieldsArePropertiesFieldsAndConstructorEager".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1365)).0), get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1365), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".p(), 1365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_eager_test())).0).release().cast())
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InObjectSlackTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InObjectSlackTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable {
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

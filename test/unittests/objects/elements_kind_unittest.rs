// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/elements-kind-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_24bc_324bc, __Cr_unique_ptr_8288_18288, __Cr_unique_ptr_9964_d9964, make_unique_T_712,
    unique_ptr_05a7, unique_ptr_2202, unique_ptr_2ae3, unique_ptr_31ab, unique_ptr_764a, unique_ptr_9e9b,
    unique_ptr_bd5a, unique_ptr_c53c, unique_ptr_d39c, unique_ptr_e311,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_f628d, base_CmpNEImpl_T_T_425_42c5b,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    allocation_type, kDontThrow, kSystemPointerSize, kSystemPointerSizeLog2, language_mode, new_js_object_type,
};
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, ElementsKindToByteSize, ElementsKindToShiftSize, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS,
    IsFastPackedElementsKind, IsHoleyElementsKind, IsHoleyElementsKindForRead, LAST_ELEMENTS_KIND,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, SYSTEM_POINTER_ELEMENTS,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

//
// Helper functions.
//

pub unsafe fn EQUALS<T: Copy, M: Copy>(isolate: *mut Isolate, left: DirectHandle<T>, right: Handle<M>) -> bool {
    if left.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(right.internal_op_deref_const_a21ff().base.base) {
        return true;
    }
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Equals(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<T, Object>(left, SourceLocation::CurrentIfDebug()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<M, Object>(
            right,
            SourceLocation::CurrentIfDebug(),
        )),
    ))
}

pub unsafe fn EQUALS_50<T: Copy, M: Copy>(
    isolate: *mut Isolate,
    left: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    right: Handle<M>,
) -> bool {
    EQUALS::<T, M>(isolate, internal_direct_handle_T_Isolate_ptr_140_6c2a3::<T>(left, isolate), right)
}

pub unsafe fn ElementsKindIsHoleyElementsKindForRead(kind: ElementsKind) -> bool {
    match kind {
        HOLEY_SMI_ELEMENTS
        | HOLEY_ELEMENTS
        | HOLEY_DOUBLE_ELEMENTS
        | HOLEY_NONEXTENSIBLE_ELEMENTS
        | HOLEY_SEALED_ELEMENTS
        | HOLEY_FROZEN_ELEMENTS => true,
        _ => false,
    }
}

pub unsafe fn ElementsKindIsHoleyElementsKind(kind: ElementsKind) -> bool {
    match kind {
        HOLEY_SMI_ELEMENTS | HOLEY_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => true,
        _ => false,
    }
}

pub unsafe fn ElementsKindIsFastPackedElementsKind(kind: ElementsKind) -> bool {
    match kind {
        PACKED_SMI_ELEMENTS | PACKED_ELEMENTS | PACKED_DOUBLE_ELEMENTS => true,
        _ => false,
    }
}

//
// Tests
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_SystemPointerElementsKind_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_SystemPointerElementsKind_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test),
    pub Setup:
        unsafe fn(*mut ElementsKindTest_SystemPointerElementsKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_SystemPointerElementsKind_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_SystemPointerElementsKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_SystemPointerElementsKind_Test_vtable {
        destroy: ElementsKindTest_SystemPointerElementsKind_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_SystemPointerElementsKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_SystemPointerElementsKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_SystemPointerElementsKind_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_SystemPointerElementsKind_Test_VTABLE.0.0.slots as *const rt::Table;
        //
        // Tests
        //
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(ElementsKindToShiftSize(SYSTEM_POINTER_ELEMENTS), kSystemPointerSizeLog2);
        rt::check!(_cmp, V8_Fatal, c"ElementsKindToShiftSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSizeLog2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(ElementsKindToByteSize(SYSTEM_POINTER_ELEMENTS), kSystemPointerSize);
        rt::check!(_cmp, V8_Fatal, c"ElementsKindToByteSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSize");
    }
}

pub static ElementsKindTest_SystemPointerElementsKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_SystemPointerElementsKind_Test_test_info_() {
    *ElementsKindTest_SystemPointerElementsKind_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_05a7);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SystemPointerElementsKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_05a7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_SystemPointerElementsKind_Test>>(
                    TestFactoryImpl::<ElementsKindTest_SystemPointerElementsKind_Test>::internal_new_eb3ac1e267f73d2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_SystemPointerElementsKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectAddingProperties_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectAddingProperties_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test),
    pub Setup:
        unsafe fn(*mut ElementsKindTest_JSObjectAddingProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSObjectAddingProperties_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSObjectAddingProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSObjectAddingProperties_Test_vtable {
        destroy: ElementsKindTest_JSObjectAddingProperties_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSObjectAddingProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSObjectAddingProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSObjectAddingProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSObjectAddingProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let empty_fixed_array =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
            0,
        );
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            object,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        let _cmp = CmpLEImpl_u32_u32(
            1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1u <= object->property_array()->length().value()");
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ElementsKindTest_JSObjectAddingProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSObjectAddingProperties_Test_test_info_() {
    *ElementsKindTest_JSObjectAddingProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_24bc_324bc);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectAddingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                102,
            ),
            __Cr_unique_ptr_24bc_324bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSObjectAddingProperties_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSObjectAddingProperties_Test>::internal_new_e82df(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSObjectAddingProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectInObjectAddingProperties_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectInObjectAddingProperties_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSObjectInObjectAddingProperties_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSObjectInObjectAddingProperties_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSObjectInObjectAddingProperties_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSObjectInObjectAddingProperties_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSObjectInObjectAddingProperties_Test),
    pub Setup: unsafe fn(
        *mut ElementsKindTest_JSObjectInObjectAddingProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSObjectInObjectAddingProperties_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSObjectInObjectAddingProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSObjectInObjectAddingProperties_Test_vtable {
        destroy: ElementsKindTest_JSObjectInObjectAddingProperties_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSObjectInObjectAddingProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSObjectInObjectAddingProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSObjectInObjectAddingProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSObjectInObjectAddingProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let empty_fixed_array =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let nof_inobject_properties: i32 = 10;
        // Force in object properties by changing the expected_nof_properties
        // (we always reserve 8 inobject properties slack on top).
        SharedFunctionInfo::set_expected_nof_properties(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            nof_inobject_properties.wrapping_sub(8) as u8,
        );
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // We have reserved space for in-object properties, hence adding up to
        // |nof_inobject_properties| will not create a property store.
        for i in 0..nof_inobject_properties {
            let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"property".as_ptr(),
                i,
            );
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                object,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                value,
                NONE,
            )
            .Check();
        }
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding one more property will not fit in the in-object properties, thus
        // creating a property store.
        let index = nof_inobject_properties.wrapping_add(1);
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
            index,
        );
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            object,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        // There must be at least 1 element in the properties store.
        let _cmp = CmpLEImpl_u32_u32(
            1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1u <= object->property_array()->length().value()");
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ElementsKindTest_JSObjectInObjectAddingProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSObjectInObjectAddingProperties_Test_test_info_() {
    *ElementsKindTest_JSObjectInObjectAddingProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd5a);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectInObjectAddingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_bd5a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSObjectInObjectAddingProperties_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSObjectInObjectAddingProperties_Test>::internal_new_7b7cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSObjectInObjectAddingProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectAddingElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSObjectAddingElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test),
    pub Setup: unsafe fn(*mut ElementsKindTest_JSObjectAddingElements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSObjectAddingElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSObjectAddingElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSObjectAddingElements_Test_vtable {
        destroy: ElementsKindTest_JSObjectAddingElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSObjectAddingElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSObjectAddingElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSObjectAddingElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSObjectAddingElements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let empty_fixed_array =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding an indexed element initializes the elements array.
        let mut name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            object,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // No change in elements_kind => no map transition.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1u <= object->elements()->length().value()");
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                rt::EMPTY.as_ptr(),
                i as i32,
            );
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                object,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                value,
                NONE,
            )
            .Check();
        }
        // No change in elements_kind => no map transition.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            non_dict_backing_store_limit,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"non_dict_backing_store_limit <= object->elements()->length().value()");
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"100000000".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            object,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // Change in elements_kind => map transition.
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"object->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            DICTIONARY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"DICTIONARY_ELEMENTS == object->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            non_dict_backing_store_limit,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"non_dict_backing_store_limit <= object->elements()->length().value()");
    }
}

pub static ElementsKindTest_JSObjectAddingElements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSObjectAddingElements_Test_test_info_() {
    *ElementsKindTest_JSObjectAddingElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31ab);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectAddingElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_31ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSObjectAddingElements_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSObjectAddingElements_Test>::internal_new_e6aa9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSObjectAddingElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingProperties_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingProperties_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test),
    pub Setup: unsafe fn(*mut ElementsKindTest_JSArrayAddingProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArrayAddingProperties_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArrayAddingProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArrayAddingProperties_Test_vtable {
        destroy: ElementsKindTest_JSArrayAddingProperties_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArrayAddingProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArrayAddingProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArrayAddingProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArrayAddingProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let empty_fixed_array =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>);
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            factory,
            PACKED_SMI_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        let previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Smi::ToInt(array->length())");
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
            0,
        );
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // No change in elements_kind but added property => new map.
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        let _cmp = CmpLEImpl_u32_u32(
            1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1u <= array->property_array()->length().value()");
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Smi::ToInt(array->length())");
    }
}

pub static ElementsKindTest_JSArrayAddingProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArrayAddingProperties_Test_test_info_() {
    *ElementsKindTest_JSArrayAddingProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9964_d9964);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArrayAddingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                226,
            ),
            __Cr_unique_ptr_9964_d9964::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSArrayAddingProperties_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSArrayAddingProperties_Test>::internal_new_340a0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArrayAddingProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test),
    pub Setup: unsafe fn(*mut ElementsKindTest_JSArrayAddingElements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArrayAddingElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArrayAddingElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArrayAddingElements_Test_vtable {
        destroy: ElementsKindTest_JSArrayAddingElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArrayAddingElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArrayAddingElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArrayAddingElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArrayAddingElements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let empty_fixed_array =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::internal_empty_property_array_3d890(factory as *mut FactoryBase<Factory>);
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            factory,
            PACKED_SMI_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        let previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        rt::check!(
            EQUALS_50::<FixedArrayBase, FixedArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                empty_fixed_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Smi::ToInt(array->length())");
        // Adding an indexed element initializes the elements array.
        let mut name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // No change in elements_kind => no map transition.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            1,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
                    .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1u <= array->elements()->length().value()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                rt::EMPTY.as_ptr(),
                i as i32,
            );
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                value,
                NONE,
            )
            .Check();
        }
        // No change in elements_kind => no map transition.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            non_dict_backing_store_limit,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
                    .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"non_dict_backing_store_limit <= array->elements()->length().value()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            non_dict_backing_store_limit,
            Smi::ToUInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"non_dict_backing_store_limit == Smi::ToUInt(array->length())");
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        let index: i32 = 100000000;
        name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            rt::EMPTY.as_ptr(),
            index,
        );
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        // Change in elements_kind => map transition.
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            DICTIONARY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"DICTIONARY_ELEMENTS == array->map()->elements_kind()");
        rt::check!(
            EQUALS_50::<PropertyArray, PropertyArray>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                JSReceiver::property_array(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                empty_property_array
            ),
            V8_Fatal,
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        let _cmp = CmpLEImpl_u32_u32(
            non_dict_backing_store_limit,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
                    .op_arrow(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"non_dict_backing_store_limit <= array->elements()->length().value()");
        let _cmp = CmpLEImpl_u32_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
                    .op_arrow(),
            )),
            index as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"array->elements()->length().value() <= static_cast<uint32_t>(index)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            index.wrapping_add(1),
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"index + 1 == Smi::ToInt(array->length())");
    }
}

pub static ElementsKindTest_JSArrayAddingElements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArrayAddingElements_Test_test_info_() {
    *ElementsKindTest_JSArrayAddingElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c53c);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArrayAddingElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                255,
            ),
            unique_ptr_c53c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSArrayAddingElements_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSArrayAddingElements_Test>::internal_new_4c59dfb04aa0d741(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArrayAddingElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test),
    pub Setup: unsafe fn(
        *mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_vtable {
        destroy: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let value_smi = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let value_string = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"value".as_ptr(),
        ));
        let value_double =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                3.1415,
            ));
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            factory,
            PACKED_SMI_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        let mut previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Smi::ToInt(array->length())");
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        // no change in elements_kind => no map transition
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        rt::check!(
            JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                language_mode::kSloppy
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Add a couple of elements again.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_SMI_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        // Adding a string to the array changes from FAST_HOLEY_SMI to FAST_HOLEY.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_string,
            NONE,
        )
        .Check();
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // We don't transition back to FAST_SMI even if we remove the string.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        // Adding a double doesn't change the map either.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_double,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
    }
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_test_info_() {
    *ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8288_18288);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArrayAddingElementsGeneralizingiFastSmiElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    312,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                312,
            ),
            __Cr_unique_ptr_8288_18288::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test>,
                >(TestFactoryImpl::<
                    ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test,
                >::internal_new_13b62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArrayAddingElementsGeneralizingiFastSmiElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test),
    pub Setup: unsafe fn(
        *mut ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_vtable {
        destroy: ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let value_smi = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let value_string = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"value".as_ptr(),
        ));
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            factory,
            PACKED_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        let mut previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_ELEMENTS,
            Map::elements_kind(previous_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_ELEMENTS == previous_map->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Smi::ToInt(array->length())");
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        // no change in elements_kind => no map transition
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        rt::check!(
            JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                language_mode::kSloppy
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Add a couple of elements, elements_kind stays HOLEY.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_string,
            NONE,
        )
        .Check();
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
    }
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_test_info_() {
    *ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d39c);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArrayAddingElementsGeneralizingFastElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    384,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                384,
            ),
            unique_ptr_d39c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test>,
                >(TestFactoryImpl::<
                    ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test,
                >::internal_new_9dee8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArrayAddingElementsGeneralizingFastElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test),
    pub Setup: unsafe fn(
        *mut ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_vtable {
        destroy: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let value_smi = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let value_string = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"value".as_ptr(),
        ));
        let value_double =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                3.1415,
            ));
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            factory,
            PACKED_SMI_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        let mut previous_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // `array[0] = value_double` changes |elements_kind| to
        // PACKED_DOUBLE_ELEMENTS.
        let mut name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_double,
            NONE,
        )
        .Check();
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_DOUBLE_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // `array[1] = value_smi` doesn't alter the |elements_kind|.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_smi,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            PACKED_DOUBLE_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        rt::check!(
            JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                language_mode::kSloppy
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_DOUBLE_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Filling the hole `array[0] = value_smi` again doesn't transition back.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_double,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_DOUBLE_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        // Adding a string to the array changes to elements_kind PACKED_ELEMENTS.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_string,
            NONE,
        )
        .Check();
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() != *previous_map");
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            HOLEY_ELEMENTS,
            Map::elements_kind(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Smi::ToInt(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Smi::ToInt(array->length())");
        previous_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Adding a double doesn't change the map.
        name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        ));
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value_double,
            NONE,
        )
        .Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            previous_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->map() == *previous_map");
    }
}

pub static ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_test_info_() {
    *ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2202);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArrayAddingElementsGeneralizingiFastDoubleElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    431,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                431,
            ),
            unique_ptr_2202::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test>,
                >(TestFactoryImpl::<
                    ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test,
                >::internal_new_b01f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArrayAddingElementsGeneralizingiFastDoubleElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsHoleyElementsKindForRead_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsHoleyElementsKindForRead_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test),
    pub Setup:
        unsafe fn(*mut ElementsKindTest_IsHoleyElementsKindForRead_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_IsHoleyElementsKindForRead_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_IsHoleyElementsKindForRead_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_IsHoleyElementsKindForRead_Test_vtable {
        destroy: ElementsKindTest_IsHoleyElementsKindForRead_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_IsHoleyElementsKindForRead_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_IsHoleyElementsKindForRead_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_IsHoleyElementsKindForRead_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_IsHoleyElementsKindForRead_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= LAST_ELEMENTS_KIND as i32 {
            let kind = i as ElementsKind;
            let _cmp =
                CmpEQImpl_bool_bool(ElementsKindIsHoleyElementsKindForRead(kind), IsHoleyElementsKindForRead(kind));
            rt::check!(
                _cmp,
                V8_Fatal,
                c"ElementsKindIsHoleyElementsKindForRead(kind) == IsHoleyElementsKindForRead(kind)"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static ElementsKindTest_IsHoleyElementsKindForRead_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_IsHoleyElementsKindForRead_Test_test_info_() {
    *ElementsKindTest_IsHoleyElementsKindForRead_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e9b);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsHoleyElementsKindForRead".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    500,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                500,
            ),
            unique_ptr_9e9b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_IsHoleyElementsKindForRead_Test>>(
                    TestFactoryImpl::<ElementsKindTest_IsHoleyElementsKindForRead_Test>::internal_new_07183(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_IsHoleyElementsKindForRead_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsHoleyElementsKind_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsHoleyElementsKind_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test),
    pub Setup: unsafe fn(*mut ElementsKindTest_IsHoleyElementsKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_IsHoleyElementsKind_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_IsHoleyElementsKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_IsHoleyElementsKind_Test_vtable {
        destroy: ElementsKindTest_IsHoleyElementsKind_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_IsHoleyElementsKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_IsHoleyElementsKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_IsHoleyElementsKind_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_IsHoleyElementsKind_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= LAST_ELEMENTS_KIND as i32 {
            let kind = i as ElementsKind;
            let _cmp = CmpEQImpl_bool_bool(ElementsKindIsHoleyElementsKind(kind), IsHoleyElementsKind(kind));
            rt::check!(_cmp, V8_Fatal, c"ElementsKindIsHoleyElementsKind(kind) == IsHoleyElementsKind(kind)");
            i = i.wrapping_add(1);
        }
    }
}

pub static ElementsKindTest_IsHoleyElementsKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_IsHoleyElementsKind_Test_test_info_() {
    *ElementsKindTest_IsHoleyElementsKind_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_764a);
            string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsHoleyElementsKind".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        508,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                    508,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                    508,
                ),
                unique_ptr_764a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_IsHoleyElementsKind_Test>>(
                        TestFactoryImpl::<ElementsKindTest_IsHoleyElementsKind_Test>::internal_new_7148b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ElementsKindTest_IsHoleyElementsKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsFastPackedElementsKind_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_IsFastPackedElementsKind_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test),
    pub Setup:
        unsafe fn(*mut ElementsKindTest_IsFastPackedElementsKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_IsFastPackedElementsKind_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_IsFastPackedElementsKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_IsFastPackedElementsKind_Test_vtable {
        destroy: ElementsKindTest_IsFastPackedElementsKind_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_IsFastPackedElementsKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_IsFastPackedElementsKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_IsFastPackedElementsKind_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_IsFastPackedElementsKind_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= LAST_ELEMENTS_KIND as i32 {
            let kind = i as ElementsKind;
            let _cmp = CmpEQImpl_bool_bool(ElementsKindIsFastPackedElementsKind(kind), IsFastPackedElementsKind(kind));
            rt::check!(_cmp, V8_Fatal, c"ElementsKindIsFastPackedElementsKind(kind) == IsFastPackedElementsKind(kind)");
            i = i.wrapping_add(1);
        }
    }
}

pub static ElementsKindTest_IsFastPackedElementsKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_IsFastPackedElementsKind_Test_test_info_() {
    *ElementsKindTest_IsFastPackedElementsKind_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ae3);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsFastPackedElementsKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_2ae3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_IsFastPackedElementsKind_Test>>(
                    TestFactoryImpl::<ElementsKindTest_IsFastPackedElementsKind_Test>::internal_new_d8469(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_IsFastPackedElementsKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArraySetLengthDictionaryElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTest_JSArraySetLengthDictionaryElements_Test_vtable {
    pub destroy: unsafe fn(*mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test),
    pub delete: unsafe fn(*mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test),
    pub SetUp: unsafe fn(*mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test),
    pub TearDown: unsafe fn(*mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test),
    pub TestBody: unsafe fn(*mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test),
    pub Setup: unsafe fn(
        *mut ElementsKindTest_JSArraySetLengthDictionaryElements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElementsKindTest_JSArraySetLengthDictionaryElements_Test_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTest_JSArraySetLengthDictionaryElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsKindTest_JSArraySetLengthDictionaryElements_Test_vtable {
        destroy: ElementsKindTest_JSArraySetLengthDictionaryElements_Test::dtor,
        delete: |p0| unsafe {
            ElementsKindTest_JSArraySetLengthDictionaryElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ElementsKindTest_JSArraySetLengthDictionaryElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ElementsKindTest_JSArraySetLengthDictionaryElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ElementsKindTest_JSArraySetLengthDictionaryElements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Array".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ));
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            PACKED_SMI_ELEMENTS,
            0,
            0,
            array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            allocation_type::kYoung,
        ));
        // Set array length to 0.
        JSArray::SetLength(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            array,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Number(
                &raw mut gtest_ar,
                c"Smi::zero()".as_ptr(),
                c"array->length()".as_ptr(),
                &Smi::zero(),
                &JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        532,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSObject::HasSmiOrObjectElements(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"array->HasSmiOrObjectElements()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // array[0] = name.
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
            0,
            DirectHandle::<Object>::new_T_669::<String_>(name),
            kDontThrow,
        )
        .Check();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Number(
                &raw mut gtest_ar,
                c"Smi::FromInt(1)".as_ptr(),
                c"array->length()".as_ptr(),
                &Smi::FromInt(1),
                &JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut element = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
                0,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_ref::<String_>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.internal_op_deref_const_1a7e3(),
                &name.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Set array length with large value exceeding Smi range.
        let large_length = Smi::kMaxValue as u32 + 1;
        JSArray::SetLength(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            array,
            large_length,
        );
        let mut int_length: u32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Object::ToArrayIndex(
                    JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                    &raw mut int_length,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        548,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::ToArrayIndex(array->length(), &int_length)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"large_length".as_ptr(),
                c"int_length".as_ptr(),
                &raw const large_length,
                &raw const int_length,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSObject::HasDictionaryElements(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        550,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"array->HasDictionaryElements()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // array[length] = name.
        Object::SetElement(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
            int_length,
            DirectHandle::<Object>::new_T_669::<String_>(name),
            kDontThrow,
        )
        .Check();
        let mut new_int_length: u32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Object::ToArrayIndex(
                    JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                    &raw mut new_int_length,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        557,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::ToArrayIndex(array->length(), &new_int_length)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"int_length + 1".as_ptr(),
                c"new_int_length".as_ptr(),
                &int_length.wrapping_add(1),
                &raw const new_int_length,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        558,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        element = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
                int_length,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_ref::<String_>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.internal_op_deref_const_1a7e3(),
                &name.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        element = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
                0,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Object_ref::<String_>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.internal_op_deref_const_1a7e3(),
                &name.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
    }
}

pub static ElementsKindTest_JSArraySetLengthDictionaryElements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ElementsKindTest_JSArraySetLengthDictionaryElements_Test_test_info_() {
    *ElementsKindTest_JSArraySetLengthDictionaryElements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e311);
        string::ctor_0(t_1.p(), c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSArraySetLengthDictionaryElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_e311::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElementsKindTest_JSArraySetLengthDictionaryElements_Test>>(
                    TestFactoryImpl::<ElementsKindTest_JSArraySetLengthDictionaryElements_Test>::internal_new_67261(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTest_JSArraySetLengthDictionaryElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

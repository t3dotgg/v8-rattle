// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/array-list-unittest.cc

use crate::lib::memory::{UniquePtrArrayListTestArrayListTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTestArrayListTest {
    pub base: TestWithContext,
}

impl ArrayListTestArrayListTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let mut array = DirectHandle::<ArrayList>::from_handle(FactoryBase::<Factory>::empty_array_list::<Isolate>(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &0,
                SafeHeapObjectSize::value_move(&mut ArrayList::ulength(array.arrow().arrow().arrow())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        array = ArrayList::add_object(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            array,
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(100),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )),
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &1,
                SafeHeapObjectSize::value_move(&mut ArrayList::ulength(array.arrow().arrow().arrow())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    0,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        array = ArrayList::add_object_object(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            array,
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(200),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(300),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )),
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &3,
                SafeHeapObjectSize::value_move(&mut ArrayList::ulength(array.arrow().arrow().arrow())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    0,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"Smi::ToInt(array->get(1))".as_ptr(),
                &200,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    1,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"300".as_ptr(),
                c"Smi::ToInt(array->get(2))".as_ptr(),
                &300,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    2,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TaggedArrayBase::<ArrayList, Object, HeapObject>::set(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<ArrayList, Object, HeapObject>,
            2,
            Smi::from_int(400),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"400".as_ptr(),
                c"Smi::ToInt(array->get(2))".as_ptr(),
                &400,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    2,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TaggedArrayBase::<ArrayList, Object, HeapObject>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<ArrayList, Object, HeapObject>,
            2,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    .undefined_value()
                    .base
                    .base
                    .base,
            ),
            DEFAULT_MODE,
        );
        ArrayList::set_length(array.arrow().arrow().arrow(), 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &2,
                SafeHeapObjectSize::value_move(&mut ArrayList::ulength(array.arrow().arrow().arrow())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    0,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"Smi::ToInt(array->get(1))".as_ptr(),
                &200,
                &Smi::to_int(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    1,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ArrayList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                17,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrArrayListTestArrayListTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ArrayListTestArrayListTest>,
                    UniquePtrArrayListTestArrayListTest,
                >(
                    TestFactoryImpl::<ArrayListTestArrayListTest>::new_array_list_test_array_list_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ArrayListTestArrayListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_LIST_TEST_ARRAY_LIST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTestArrayListTestVtable {
    pub destroy: unsafe fn(*mut ArrayListTestArrayListTest),
    pub delete: unsafe fn(*mut ArrayListTestArrayListTest),
    pub set_up: unsafe fn(*mut ArrayListTestArrayListTest),
    pub tear_down: unsafe fn(*mut ArrayListTestArrayListTest),
    pub test_body: unsafe fn(*mut ArrayListTestArrayListTest),
    pub setup: unsafe fn(*mut ArrayListTestArrayListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_LIST_TEST_ARRAY_LIST_TEST_VTABLE: rt::Const<(rt::VTable<ArrayListTestArrayListTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayListTestArrayListTestVtable {
            destroy: ArrayListTestArrayListTest::destroy,
            delete: |p0| unsafe {
                ArrayListTestArrayListTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayListTestArrayListTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

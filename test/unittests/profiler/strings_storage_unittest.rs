// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/strings-storage-unittest.cc

use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrStringsStorageWithIsolateCopyAndConsShareStorageTest,
    UniquePtrStringsStorageWithIsolateFormatAndGetShareStorageTest, UniquePtrStringsStorageWithIsolateFormatTest,
    UniquePtrStringsStorageWithIsolateGetConsNameTest, UniquePtrStringsStorageWithIsolateGetNameFromIntTest,
    UniquePtrStringsStorageWithIsolateGetNameFromStringTest, UniquePtrStringsStorageWithIsolateGetNameFromSymbolTest,
    UniquePtrStringsStorageWithIsolateInvalidReleaseTest, UniquePtrStringsStorageWithIsolateRefcountingTest,
    UniquePtrStringsStorageWithIsolateTruncationTest, UniquePtrStringsStorageWithIsolateUntruncatedTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, cmp_eq_impl_13, cmp_eq_impl_5, cmp_eq_impl_i32_usize, cmp_ne_impl_tagged, v8_fatal};
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_str;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn string_eq(left: *const i8, right: *const i8) -> bool { strcmp(left, right) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromStringTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateGetNameFromStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        // One char strings are canonical on the v8 heap so use a 2 char string here.
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"xy".as_ptr(),
            AllocationType::Young,
        ));
        let stored_str = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str_.deref()));
        check!(string_eq(c"xy".as_ptr(), stored_str), c"StringEq(\"xy\", stored_str)");
        // The storage should de-duplicate the underlying char arrays and return the
        // exact same pointer for equivalent input strings.
        let stored_str_twice = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str_.deref()));
        let _cmp = cmp_eq_impl_5::<i8>(stored_str, stored_str_twice);
        rt::check!(_cmp, v8_fatal, c"stored_str == stored_str_twice");
        // Even if the input string was a different one on the v8 heap, if the char
        // array is the same, it should be de-duplicated.
        let str2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"xy".as_ptr(),
            AllocationType::Young,
        ));
        let _cmp = cmp_ne_impl_string(str_.deref(), str2.deref());
        rt::check!(_cmp, v8_fatal, c"*str != *str2");
        let stored_str_thrice = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str2.deref()));
        let _cmp = cmp_eq_impl_5::<i8>(stored_str_twice, stored_str_thrice);
        rt::check!(_cmp, v8_fatal, c"stored_str_twice == stored_str_thrice");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateGetNameFromStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetNameFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrStringsStorageWithIsolateGetNameFromStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateGetNameFromStringTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateGetNameFromStringTest>::new_strings_storage_with_isolate_get_name_from_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateGetNameFromStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromStringTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateGetNameFromStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateGetNameFromStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromStringTestVtable {
        destroy: StringsStorageWithIsolateGetNameFromStringTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateGetNameFromStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateGetNameFromStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromSymbolTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateGetNameFromSymbolTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let symbol = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            AllocationType::Old,
        ));
        let stored_symbol = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<Symbol>(symbol.deref()));
        check!(string_eq(c"<symbol>".as_ptr(), stored_symbol), c"StringEq(\"<symbol>\", stored_symbol)");
        let symbol2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            AllocationType::Old,
        ));
        let _cmp = cmp_ne_impl_tagged::<Symbol>(symbol.deref(), symbol2.deref());
        rt::check!(_cmp, v8_fatal, c"*symbol != *symbol2");
        let stored_symbol2 = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<Symbol>(symbol2.deref()));
        let _cmp = cmp_eq_impl_5::<i8>(stored_symbol, stored_symbol2);
        rt::check!(_cmp, v8_fatal, c"stored_symbol == stored_symbol2");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_name_from_symbol_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateGetNameFromSymbolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetNameFromSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrStringsStorageWithIsolateGetNameFromSymbolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateGetNameFromSymbolTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateGetNameFromSymbolTest>::new_strings_storage_with_isolate_get_name_from_symbol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateGetNameFromSymbolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromSymbolTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateGetNameFromSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateGetNameFromSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromSymbolTestVtable {
        destroy: StringsStorageWithIsolateGetNameFromSymbolTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateGetNameFromSymbolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateGetNameFromSymbolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetConsNameTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateGetConsNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"xy".as_ptr(),
            AllocationType::Young,
        ));
        let empty_prefix_str = StringsStorage::get_cons_name(
            storage,
            rt::EMPTY.as_ptr(),
            <Tagged<Name>>::from_tagged::<String>(str_.deref()),
        );
        check!(string_eq(c"xy".as_ptr(), empty_prefix_str), c"StringEq(\"xy\", empty_prefix_str)");
        let get_str = StringsStorage::get_cons_name(
            storage,
            c"get ".as_ptr(),
            <Tagged<Name>>::from_tagged::<String>(str_.deref()),
        );
        check!(string_eq(c"get xy".as_ptr(), get_str), c"StringEq(\"get xy\", get_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_cons_name_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateGetConsNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetConsName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrStringsStorageWithIsolateGetConsNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateGetConsNameTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateGetConsNameTest>::new_strings_storage_with_isolate_get_cons_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateGetConsNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetConsNameTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateGetConsNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateGetConsNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateGetConsNameTestVtable {
        destroy: StringsStorageWithIsolateGetConsNameTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateGetConsNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateGetConsNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromIntTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateGetNameFromIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let mut stored_str = StringsStorage::get_name_i32(storage, 0);
        check!(string_eq(c"0".as_ptr(), stored_str), c"StringEq(\"0\", stored_str)");
        stored_str = StringsStorage::get_name_i32(storage, i32::MAX);
        check!(string_eq(c"2147483647".as_ptr(), stored_str), c"StringEq(\"2147483647\", stored_str)");
        stored_str = StringsStorage::get_name_i32(storage, i32::MIN);
        rt::local!(str_negative_int, [i8; 12]);
        rt::snprintf(str_negative_int as *mut i8, size_of::<[i8; 12]>(), c"%d".as_ptr(), rt::va!(i32::MIN));
        check!(string_eq(str_negative_int as *const i8, stored_str), c"StringEq(str_negative_int, stored_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_name_from_int_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateGetNameFromIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetNameFromInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrStringsStorageWithIsolateGetNameFromIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateGetNameFromIntTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateGetNameFromIntTest>::new_strings_storage_with_isolate_get_name_from_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateGetNameFromIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromIntTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateGetNameFromIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateGetNameFromIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromIntTestVtable {
        destroy: StringsStorageWithIsolateGetNameFromIntTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateGetNameFromIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateGetNameFromIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateFormatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateFormatTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let xy: *const i8 = c"xy".as_ptr();
        let stored_str = StringsStorage::get_formatted(storage, c"%s".as_ptr(), rt::va!(xy));
        check!(string_eq(c"xy".as_ptr(), stored_str), c"StringEq(\"xy\", stored_str)");
        // Check that the string is copied.
        let _cmp = cmp_ne_impl_str(xy, stored_str);
        rt::check!(_cmp, v8_fatal, c"xy != stored_str");
        let formatted_str = StringsStorage::get_formatted(storage, c"%s / %s".as_ptr(), rt::va!(xy, xy));
        check!(string_eq(c"xy / xy".as_ptr(), formatted_str), c"StringEq(\"xy / xy\", formatted_str)");
        // A different format specifier that results in the same string should share
        // the string in storage.
        let formatted_str2 = StringsStorage::get_formatted(storage, c"%s".as_ptr(), rt::va!(c"xy / xy".as_ptr()));
        let _cmp = cmp_eq_impl_5::<i8>(formatted_str, formatted_str2);
        rt::check!(_cmp, v8_fatal, c"formatted_str == formatted_str2");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_format_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateFormatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Format".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrStringsStorageWithIsolateFormatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateFormatTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateFormatTest>::new_strings_storage_with_isolate_format_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateFormatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateFormatTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateFormatTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateFormatTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateFormatTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateFormatTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateFormatTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateFormatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateFormatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateFormatTestVtable {
        destroy: StringsStorageWithIsolateFormatTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateFormatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateFormatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateFormatAndGetShareStorageTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateFormatAndGetShareStorageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"xy".as_ptr(),
            AllocationType::Young,
        ));
        let stored_str = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str_.deref()));
        let formatted_str = StringsStorage::get_formatted(storage, c"%s".as_ptr(), rt::va!(c"xy".as_ptr()));
        let _cmp = cmp_eq_impl_5::<i8>(stored_str, formatted_str);
        rt::check!(_cmp, v8_fatal, c"stored_str == formatted_str");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_format_and_get_share_storage_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateFormatAndGetShareStorageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FormatAndGetShareStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrStringsStorageWithIsolateFormatAndGetShareStorageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateFormatAndGetShareStorageTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateFormatAndGetShareStorageTest>::new_strings_storage_with_isolate_format_and_get_share_storage_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateFormatAndGetShareStorageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateFormatAndGetShareStorageTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest),
    pub setup:
        unsafe fn(*mut StringsStorageWithIsolateFormatAndGetShareStorageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateFormatAndGetShareStorageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateFormatAndGetShareStorageTestVtable {
        destroy: StringsStorageWithIsolateFormatAndGetShareStorageTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateFormatAndGetShareStorageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateFormatAndGetShareStorageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateRefcountingTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateRefcountingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let a = StringsStorage::get_copy(storage, c"12".as_ptr());
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        let b = StringsStorage::get_copy(storage, c"12".as_ptr());
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        // Ensure that we deduplicate the string.
        let _cmp = cmp_eq_impl_5::<i8>(a, b);
        rt::check!(_cmp, v8_fatal, c"a == b");
        check!(StringsStorage::release(storage, a), c"storage.Release(a)");
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        check!(StringsStorage::release(storage, b), c"storage.Release(b)");
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 0);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 0");
        let _cmp = cmp_eq_impl_i32_usize(0, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"0 == storage.GetStringSize()");
        check!(!StringsStorage::release(storage, c"12".as_ptr()), c"!storage.Release(\"12\")");
        // Verify that other constructors refcount as intended.
        let c = StringsStorage::get_formatted(storage, c"%d".as_ptr(), rt::va!(12i32));
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        let d = StringsStorage::get_name_i32(storage, 12);
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        let _cmp = cmp_eq_impl_5::<i8>(c, d);
        rt::check!(_cmp, v8_fatal, c"c == d");
        check!(StringsStorage::release(storage, c), c"storage.Release(c)");
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_i32_usize(2, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"2 == storage.GetStringSize()");
        check!(StringsStorage::release(storage, d), c"storage.Release(d)");
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 0);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 0");
        let _cmp = cmp_eq_impl_i32_usize(0, StringsStorage::get_string_size(storage));
        rt::check!(_cmp, v8_fatal, c"0 == storage.GetStringSize()");
        check!(!StringsStorage::release(storage, c"12".as_ptr()), c"!storage.Release(\"12\")");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_refcounting_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateRefcountingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Refcounting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrStringsStorageWithIsolateRefcountingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateRefcountingTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateRefcountingTest>::new_strings_storage_with_isolate_refcounting_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateRefcountingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateRefcountingTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateRefcountingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateRefcountingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateRefcountingTestVtable {
        destroy: StringsStorageWithIsolateRefcountingTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateRefcountingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateRefcountingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateInvalidReleaseTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateInvalidReleaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        // If we attempt to release a string not being managed by the StringsStorage,
        // return false.
        check!(!StringsStorage::release(storage, c"12".as_ptr()), c"!storage.Release(\"12\")");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_invalid_release_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateInvalidReleaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidRelease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrStringsStorageWithIsolateInvalidReleaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateInvalidReleaseTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateInvalidReleaseTest>::new_strings_storage_with_isolate_invalid_release_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateInvalidReleaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateInvalidReleaseTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateInvalidReleaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateInvalidReleaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateInvalidReleaseTestVtable {
        destroy: StringsStorageWithIsolateInvalidReleaseTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateInvalidReleaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateInvalidReleaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateCopyAndConsShareStorageTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateCopyAndConsShareStorageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct((*V8_FLAGS.p()).heap_snapshot_string_limit.value()));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let copy_str = StringsStorage::get_copy(storage, c"get foo".as_ptr());
        let cons_str = StringsStorage::get_cons_name(
            storage,
            c"get ".as_ptr(),
            <Tagged<Name>>::from_tagged::<String>(str_.deref()),
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(StringsStorage::get_string_count_for_testing(storage), 1);
        rt::check!(_cmp, v8_fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = cmp_eq_impl_5::<i8>(copy_str, cons_str);
        rt::check!(_cmp, v8_fatal, c"copy_str == cons_str");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_copy_and_cons_share_storage_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateCopyAndConsShareStorageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyAndConsShareStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrStringsStorageWithIsolateCopyAndConsShareStorageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateCopyAndConsShareStorageTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateCopyAndConsShareStorageTest>::new_strings_storage_with_isolate_copy_and_cons_share_storage_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateCopyAndConsShareStorageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateCopyAndConsShareStorageTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest),
    pub setup:
        unsafe fn(*mut StringsStorageWithIsolateCopyAndConsShareStorageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateCopyAndConsShareStorageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateCopyAndConsShareStorageTestVtable {
        destroy: StringsStorageWithIsolateCopyAndConsShareStorageTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateCopyAndConsShareStorageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateCopyAndConsShareStorageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateTruncationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateTruncationTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(storage = StringsStorage::construct(2));
            let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                )) as *mut FactoryBase<Factory>,
                c"foobar".as_ptr(),
                AllocationType::Young,
            ));
            let stored_str = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str_.deref()));
            check!(string_eq(c"fo".as_ptr(), stored_str), c"StringEq(\"fo\", stored_str)");
        }
        {
            rt::object!(storage = StringsStorage::construct(0));
            let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                )) as *mut FactoryBase<Factory>,
                c"foobar".as_ptr(),
                AllocationType::Young,
            ));
            let stored_str = StringsStorage::get_name(storage, <Tagged<Name>>::from_tagged::<String>(str_.deref()));
            check!(string_eq(c"foobar".as_ptr(), stored_str), c"StringEq(\"foobar\", stored_str)");
        }
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_truncation_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateTruncationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Truncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrStringsStorageWithIsolateTruncationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateTruncationTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateTruncationTest>::new_strings_storage_with_isolate_truncation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateTruncationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateTruncationTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateTruncationTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateTruncationTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateTruncationTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateTruncationTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateTruncationTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateTruncationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateTruncationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateTruncationTestVtable {
        destroy: StringsStorageWithIsolateTruncationTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateTruncationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateTruncationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateUntruncatedTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsStorageWithIsolateUntruncatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(storage = StringsStorage::construct(2));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            c"foobar".as_ptr(),
            AllocationType::Young,
        ));
        let stored_str = StringsStorage::get_untruncated(storage, str_.deref());
        check!(string_eq(c"foobar".as_ptr(), stored_str), c"StringEq(\"foobar\", stored_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_untruncated_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsStorageWithIsolateUntruncatedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Untruncated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrStringsStorageWithIsolateUntruncatedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsStorageWithIsolateUntruncatedTest>>(TestFactoryImplVtable::<StringsStorageWithIsolateUntruncatedTest>::new_strings_storage_with_isolate_untruncated_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolateUntruncatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateUntruncatedTestVtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest),
    pub delete: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest),
    pub set_up: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest),
    pub tear_down: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest),
    pub test_body: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest),
    pub setup: unsafe fn(*mut StringsStorageWithIsolateUntruncatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolateUntruncatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolateUntruncatedTestVtable {
        destroy: StringsStorageWithIsolateUntruncatedTest::destroy,
        delete: |p0| unsafe {
            StringsStorageWithIsolateUntruncatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsStorageWithIsolateUntruncatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

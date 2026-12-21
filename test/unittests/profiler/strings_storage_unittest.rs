// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/strings-storage-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_3, check_ne, check_ne_2, v8_fatal};
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::name::Symbol;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn string_eq(left: Ptr<i8>, right: Ptr<i8>) -> bool { strcmp(left.raw(), right.raw()) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolateGetNameFromStringTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateGetNameFromStringTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateGetNameFromStringTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        // One char strings are canonical on the v8 heap so use a 2 char string here.
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"xy".p(), AllocationType::Young),
        );
        let stored_str = storage.get_name(Tagged::from_tagged(str_.deref()));
        check!(string_eq(c"xy".p(), stored_str), c"StringEq(\"xy\", stored_str)");
        // The storage should de-duplicate the underlying char arrays and return the
        // exact same pointer for equivalent input strings.
        let stored_str_twice = storage.get_name(Tagged::from_tagged(str_.deref()));
        check_eq!(stored_str, stored_str_twice, c"stored_str == stored_str_twice");
        // Even if the input string was a different one on the v8 heap, if the char
        // array is the same, it should be de-duplicated.
        let str2 = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"xy".p(), AllocationType::Young),
        );
        let _cmp = cmp_ne_impl_string(str_.deref(), str2.deref());
        rt::check!(_cmp, v8_fatal, c"*str != *str2");
        let stored_str_thrice = storage.get_name(Tagged::from_tagged(str2.deref()));
        check_eq!(stored_str_twice, stored_str_thrice, c"stored_str_twice == stored_str_thrice");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"GetNameFromString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 21), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateGetNameFromStringTest>(TestFactoryImpl::<StringsStorageWithIsolateGetNameFromStringTest>::new_strings_storage_with_isolate_get_name_from_string_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateGetNameFromStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromStringTestVtable {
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
pub struct StringsStorageWithIsolateGetNameFromSymbolTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateGetNameFromSymbolTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateGetNameFromSymbolTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let symbol = <DirectHandle<Symbol>>::from_handle(self.isolate().factory().new_symbol(AllocationType::Old));
        let stored_symbol = storage.get_name(Tagged::from_tagged(symbol.deref()));
        check!(string_eq(c"<symbol>".p(), stored_symbol), c"StringEq(\"<symbol>\", stored_symbol)");
        let symbol2 = <DirectHandle<Symbol>>::from_handle(self.isolate().factory().new_symbol(AllocationType::Old));
        check_ne_2!(symbol.deref(), symbol2.deref(), c"*symbol != *symbol2");
        let stored_symbol2 = storage.get_name(Tagged::from_tagged(symbol2.deref()));
        check_eq!(stored_symbol, stored_symbol2, c"stored_symbol == stored_symbol2");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_name_from_symbol_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"GetNameFromSymbol".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 44), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateGetNameFromSymbolTest>(TestFactoryImpl::<StringsStorageWithIsolateGetNameFromSymbolTest>::new_strings_storage_with_isolate_get_name_from_symbol_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateGetNameFromSymbolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_SYMBOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromSymbolTestVtable {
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
pub struct StringsStorageWithIsolateGetConsNameTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateGetConsNameTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateGetConsNameTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"xy".p(), AllocationType::Young),
        );
        let empty_prefix_str = storage.get_cons_name(Ptr::new(rt::EMPTY.as_ptr()), Tagged::from_tagged(str_.deref()));
        check!(string_eq(c"xy".p(), empty_prefix_str), c"StringEq(\"xy\", empty_prefix_str)");
        let get_str = storage.get_cons_name(c"get ".p(), Tagged::from_tagged(str_.deref()));
        check!(string_eq(c"get xy".p(), get_str), c"StringEq(\"get xy\", get_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_cons_name_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"GetConsName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 57), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateGetConsNameTest>(TestFactoryImpl::<StringsStorageWithIsolateGetConsNameTest>::new_strings_storage_with_isolate_get_cons_name_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateGetConsNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_GET_CONS_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateGetConsNameTestVtable {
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
pub struct StringsStorageWithIsolateGetNameFromIntTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateGetNameFromIntTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateGetNameFromIntTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let mut stored_str = storage.get_name_i32(0);
        check!(string_eq(c"0".p(), stored_str), c"StringEq(\"0\", stored_str)");
        stored_str = storage.get_name_i32(i32::MAX);
        check!(string_eq(c"2147483647".p(), stored_str), c"StringEq(\"2147483647\", stored_str)");
        stored_str = storage.get_name_i32(i32::MIN);
        rt::local!(str_negative_int, [i8; 12]);
        rt::snprintf(str_negative_int.cast::<i8>(), rt::len(str_negative_int), c"%d".p(), rt::va!(i32::MIN));
        check!(string_eq(str_negative_int.cast(), stored_str), c"StringEq(str_negative_int, stored_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_get_name_from_int_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"GetNameFromInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 70), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateGetNameFromIntTest>(TestFactoryImpl::<StringsStorageWithIsolateGetNameFromIntTest>::new_strings_storage_with_isolate_get_name_from_int_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateGetNameFromIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_GET_NAME_FROM_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateGetNameFromIntTestVtable {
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
pub struct StringsStorageWithIsolateFormatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateFormatTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateFormatTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let xy = c"xy".p();
        let stored_str = storage.get_formatted(c"%s".p(), rt::va!(xy));
        check!(string_eq(c"xy".p(), stored_str), c"StringEq(\"xy\", stored_str)");
        // Check that the string is copied.
        check_ne!(xy, stored_str, c"xy != stored_str");
        let formatted_str = storage.get_formatted(c"%s / %s".p(), rt::va!(xy, xy));
        check!(string_eq(c"xy / xy".p(), formatted_str), c"StringEq(\"xy / xy\", formatted_str)");
        // A different format specifier that results in the same string should share
        // the string in storage.
        let formatted_str2 = storage.get_formatted(c"%s".p(), rt::va!(c"xy / xy".p()));
        check_eq!(formatted_str, formatted_str2, c"formatted_str == formatted_str2");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_format_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"Format".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 86), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateFormatTest>(TestFactoryImpl::<StringsStorageWithIsolateFormatTest>::new_strings_storage_with_isolate_format_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateFormatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_FORMAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateFormatTestVtable {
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
pub struct StringsStorageWithIsolateFormatAndGetShareStorageTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateFormatAndGetShareStorageTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateFormatAndGetShareStorageTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"xy".p(), AllocationType::Young),
        );
        let stored_str = storage.get_name(Tagged::from_tagged(str_.deref()));
        let formatted_str = storage.get_formatted(c"%s".p(), rt::va!(c"xy".p()));
        check_eq!(stored_str, formatted_str, c"stored_str == formatted_str");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_format_and_get_share_storage_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"FormatAndGetShareStorage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 104), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateFormatAndGetShareStorageTest>(TestFactoryImpl::<StringsStorageWithIsolateFormatAndGetShareStorageTest>::new_strings_storage_with_isolate_format_and_get_share_storage_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateFormatAndGetShareStorageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_FORMAT_AND_GET_SHARE_STORAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateFormatAndGetShareStorageTestVtable {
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
pub struct StringsStorageWithIsolateRefcountingTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateRefcountingTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateRefcountingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let a = storage.get_copy(c"12".p());
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        let b = storage.get_copy(c"12".p());
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        // Ensure that we deduplicate the string.
        check_eq!(a, b, c"a == b");
        check!(storage.release(a), c"storage.Release(a)");
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        check!(storage.release(b), c"storage.Release(b)");
        check_eq_3!(storage.get_string_count_for_testing(), 0, c"storage.GetStringCountForTesting() == 0");
        check_eq_2!(0, storage.get_string_size(), c"0 == storage.GetStringSize()");
        check!(!storage.release(c"12".p()), c"!storage.Release(\"12\")");
        // Verify that other constructors refcount as intended.
        let c = storage.get_formatted(c"%d".p(), rt::va!(12i32));
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        let d = storage.get_name_i32(12);
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        check_eq!(c, d, c"c == d");
        check!(storage.release(c), c"storage.Release(c)");
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq_2!(2, storage.get_string_size(), c"2 == storage.GetStringSize()");
        check!(storage.release(d), c"storage.Release(d)");
        check_eq_3!(storage.get_string_count_for_testing(), 0, c"storage.GetStringCountForTesting() == 0");
        check_eq_2!(0, storage.get_string_size(), c"0 == storage.GetStringSize()");
        check!(!storage.release(c"12".p()), c"!storage.Release(\"12\")");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_refcounting_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"Refcounting".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 115), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateRefcountingTest>(TestFactoryImpl::<StringsStorageWithIsolateRefcountingTest>::new_strings_storage_with_isolate_refcounting_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateRefcountingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_REFCOUNTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateRefcountingTestVtable {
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
pub struct StringsStorageWithIsolateInvalidReleaseTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateInvalidReleaseTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateInvalidReleaseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        // If we attempt to release a string not being managed by the StringsStorage,
        // return false.
        check!(!storage.release(c"12".p()), c"!storage.Release(\"12\")");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_invalid_release_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidRelease".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 162)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 162), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateInvalidReleaseTest>(TestFactoryImpl::<StringsStorageWithIsolateInvalidReleaseTest>::new_strings_storage_with_isolate_invalid_release_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateInvalidReleaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_INVALID_RELEASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateInvalidReleaseTestVtable {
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
pub struct StringsStorageWithIsolateCopyAndConsShareStorageTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateCopyAndConsShareStorageTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateCopyAndConsShareStorageTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(V8_FLAGS.heap_snapshot_string_limit.value()));
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let copy_str = storage.get_copy(c"get foo".p());
        let cons_str = storage.get_cons_name(c"get ".p(), Tagged::from_tagged(str_.deref()));
        check_eq_3!(storage.get_string_count_for_testing(), 1, c"storage.GetStringCountForTesting() == 1");
        check_eq!(copy_str, cons_str, c"copy_str == cons_str");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_copy_and_cons_share_storage_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"CopyAndConsShareStorage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 170), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateCopyAndConsShareStorageTest>(TestFactoryImpl::<StringsStorageWithIsolateCopyAndConsShareStorageTest>::new_strings_storage_with_isolate_copy_and_cons_share_storage_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateCopyAndConsShareStorageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_COPY_AND_CONS_SHARE_STORAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateCopyAndConsShareStorageTestVtable {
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
pub struct StringsStorageWithIsolateTruncationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateTruncationTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateTruncationTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(storage = StringsStorage::construct(2));
            let str_ = <DirectHandle<String>>::from_handle(
                self.isolate().factory().new_string_from_ascii_checked(c"foobar".p(), AllocationType::Young),
            );
            let stored_str = storage.get_name(Tagged::from_tagged(str_.deref()));
            check!(string_eq(c"fo".p(), stored_str), c"StringEq(\"fo\", stored_str)");
        }
        rt::object!(storage = StringsStorage::construct(0));
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"foobar".p(), AllocationType::Young),
        );
        let stored_str = storage.get_name(Tagged::from_tagged(str_.deref()));
        check!(string_eq(c"foobar".p(), stored_str), c"StringEq(\"foobar\", stored_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_truncation_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"Truncation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 183), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateTruncationTest>(TestFactoryImpl::<StringsStorageWithIsolateTruncationTest>::new_strings_storage_with_isolate_truncation_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateTruncationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_TRUNCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateTruncationTestVtable {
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
pub struct StringsStorageWithIsolateUntruncatedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(StringsStorageWithIsolateUntruncatedTest, base: InternalTestWithIsolate);

impl StringsStorageWithIsolateUntruncatedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(storage = StringsStorage::construct(2));
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().new_string_from_ascii_checked(c"foobar".p(), AllocationType::Young),
        );
        let stored_str = storage.get_untruncated(str_.deref());
        check!(string_eq(c"foobar".p(), stored_str), c"StringEq(\"foobar\", stored_str)");
    }
}

pub static STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strings_storage_with_isolate_untruncated_test_test_info() {
    *STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StringsStorageWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"Untruncated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 201), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/strings-storage-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStringsStorageWithIsolateUntruncatedTest>(TestFactoryImpl::<StringsStorageWithIsolateUntruncatedTest>::new_strings_storage_with_isolate_untruncated_test())).0).release().cast())
    };
}

impl StringsStorageWithIsolateUntruncatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRINGS_STORAGE_WITH_ISOLATE_UNTRUNCATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringsStorageWithIsolateUntruncatedTestVtable {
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

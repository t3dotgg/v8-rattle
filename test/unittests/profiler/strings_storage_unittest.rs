// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/strings-storage-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpNEImpl_3cd4};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_String_, DirectHandle_Symbol};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::tagged::Tagged_Name;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_f418_712_8f418, __Cr_unique_ptr_025a_6025a, __Cr_unique_ptr_2ab5_92ab5,
    __Cr_unique_ptr_6c65_c6c65, __Cr_unique_ptr_dd64_7dd64, make_unique_0fff, make_unique_6898, make_unique_9f9c,
    make_unique_c8fa, make_unique_cf7e, make_unique_d753, make_unique_df56, make_unique_ed44, make_unique_ee9f,
    make_unique_fd26, unique_ptr_3e0b, unique_ptr_6572, unique_ptr_7674, unique_ptr_8337, unique_ptr_a11e,
    unique_ptr_c8a5, unique_ptr_eb33,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_const_i8_ptr_const_i8_ptr, CmpNEImpl_1989, CmpNEImpl_const_i8_ptr_const_i8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::internal_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn StringEq(left: *const i8, right: *const i8) -> bool { strcmp(left, right) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromString_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromString_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test),
    pub Setup:
        unsafe fn(*mut StringsStorageWithIsolate_GetNameFromString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_GetNameFromString_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_GetNameFromString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_GetNameFromString_Test_vtable {
        destroy: StringsStorageWithIsolate_GetNameFromString_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_GetNameFromString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_GetNameFromString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_GetNameFromString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_GetNameFromString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        // One char strings are canonical on the v8 heap so use a 2 char string here.
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"xy".as_ptr(),
            allocation_type::kYoung,
        ));
        let stored_str =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str_.op_deref()));
        rt::check!(StringEq(c"xy".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"xy\", stored_str)");
        // The storage should de-duplicate the underlying char arrays and return the
        // exact same pointer for equivalent input strings.
        let stored_str_twice =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str_.op_deref()));
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(stored_str, stored_str_twice);
        rt::check!(_cmp, V8_Fatal, c"stored_str == stored_str_twice");
        // Even if the input string was a different one on the v8 heap, if the char
        // array is the same, it should be de-duplicated.
        let str2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"xy".as_ptr(),
            allocation_type::kYoung,
        ));
        let _cmp = CmpNEImpl_3cd4(str_.op_deref(), str2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*str != *str2");
        let stored_str_thrice =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str2.op_deref()));
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(stored_str_twice, stored_str_thrice);
        rt::check!(_cmp, V8_Fatal, c"stored_str_twice == stored_str_thrice");
    }
}

pub static StringsStorageWithIsolate_GetNameFromString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_GetNameFromString_Test_test_info_() {
    *StringsStorageWithIsolate_GetNameFromString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ab5_92ab5);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetNameFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                21,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                21,
            ),
            __Cr_unique_ptr_2ab5_92ab5::release({
                *t_4.p() = make_unique_d753();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_GetNameFromString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromSymbol_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromSymbol_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test),
    pub Setup:
        unsafe fn(*mut StringsStorageWithIsolate_GetNameFromSymbol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_GetNameFromSymbol_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_GetNameFromSymbol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_GetNameFromSymbol_Test_vtable {
        destroy: StringsStorageWithIsolate_GetNameFromSymbol_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_GetNameFromSymbol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_GetNameFromSymbol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_GetNameFromSymbol_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_GetNameFromSymbol_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let symbol = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            allocation_type::kOld,
        ));
        let stored_symbol =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_Symbol(symbol.op_deref()));
        rt::check!(StringEq(c"<symbol>".as_ptr(), stored_symbol), V8_Fatal, c"StringEq(\"<symbol>\", stored_symbol)");
        let symbol2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            allocation_type::kOld,
        ));
        let _cmp = CmpNEImpl_1989(symbol.op_deref(), symbol2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*symbol != *symbol2");
        let stored_symbol2 =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_Symbol(symbol2.op_deref()));
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(stored_symbol, stored_symbol2);
        rt::check!(_cmp, V8_Fatal, c"stored_symbol == stored_symbol2");
    }
}

pub static StringsStorageWithIsolate_GetNameFromSymbol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_GetNameFromSymbol_Test_test_info_() {
    *StringsStorageWithIsolate_GetNameFromSymbol_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e0b);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetNameFromSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                44,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_3e0b::release({
                *t_4.p() = make_unique_6898();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_GetNameFromSymbol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetConsName_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetConsName_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_GetConsName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_GetConsName_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_GetConsName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_GetConsName_Test_vtable {
        destroy: StringsStorageWithIsolate_GetConsName_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_GetConsName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_GetConsName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_GetConsName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_GetConsName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"xy".as_ptr(),
            allocation_type::kYoung,
        ));
        let empty_prefix_str = StringsStorage::GetConsName(
            &raw mut storage,
            rt::EMPTY.as_ptr(),
            Tagged_Name::new_String_(str_.op_deref()),
        );
        rt::check!(StringEq(c"xy".as_ptr(), empty_prefix_str), V8_Fatal, c"StringEq(\"xy\", empty_prefix_str)");
        let get_str =
            StringsStorage::GetConsName(&raw mut storage, c"get ".as_ptr(), Tagged_Name::new_String_(str_.op_deref()));
        rt::check!(StringEq(c"get xy".as_ptr(), get_str), V8_Fatal, c"StringEq(\"get xy\", get_str)");
    }
}

pub static StringsStorageWithIsolate_GetConsName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_GetConsName_Test_test_info_() {
    *StringsStorageWithIsolate_GetConsName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8337);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetConsName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                57,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_8337::release({
                *t_4.p() = make_unique_ed44();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_GetConsName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromInt_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_GetNameFromInt_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_GetNameFromInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_GetNameFromInt_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_GetNameFromInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_GetNameFromInt_Test_vtable {
        destroy: StringsStorageWithIsolate_GetNameFromInt_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_GetNameFromInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_GetNameFromInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_GetNameFromInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_GetNameFromInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let mut stored_str = StringsStorage::GetName(&raw mut storage, 0);
        rt::check!(StringEq(c"0".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"0\", stored_str)");
        stored_str = StringsStorage::GetName(&raw mut storage, i32::MAX);
        rt::check!(StringEq(c"2147483647".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"2147483647\", stored_str)");
        stored_str = StringsStorage::GetName(&raw mut storage, i32::MIN);
        rt::large!(str_negative_int, [i8; 12]);
        rt::snprintf(str_negative_int as *mut i8, size_of::<[i8; 12]>(), c"%d".as_ptr(), rt::va!(i32::MIN));
        rt::check!(
            StringEq(str_negative_int as *const i8, stored_str),
            V8_Fatal,
            c"StringEq(str_negative_int, stored_str)"
        );
    }
}

pub static StringsStorageWithIsolate_GetNameFromInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_GetNameFromInt_Test_test_info_() {
    *StringsStorageWithIsolate_GetNameFromInt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a11e);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetNameFromInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                70,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_a11e::release({
                *t_4.p() = make_unique_cf7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_GetNameFromInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Format_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Format_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_Format_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_Format_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_Format_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_Format_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_Format_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_Format_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_Format_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_Format_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_Format_Test_vtable {
        destroy: StringsStorageWithIsolate_Format_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_Format_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_Format_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_Format_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_Format_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let xy: *const i8 = c"xy".as_ptr();
        let stored_str = StringsStorage::GetFormatted(&raw mut storage, c"%s".as_ptr(), rt::va!(xy));
        rt::check!(StringEq(c"xy".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"xy\", stored_str)");
        let _cmp = CmpNEImpl_const_i8_ptr_const_i8_ptr(xy, stored_str);
        rt::check!(_cmp, V8_Fatal, c"xy != stored_str");
        let formatted_str = StringsStorage::GetFormatted(&raw mut storage, c"%s / %s".as_ptr(), rt::va!(xy, xy));
        rt::check!(StringEq(c"xy / xy".as_ptr(), formatted_str), V8_Fatal, c"StringEq(\"xy / xy\", formatted_str)");
        // A different format specifier that results in the same string should share
        // the string in storage.
        let formatted_str2 =
            StringsStorage::GetFormatted(&raw mut storage, c"%s".as_ptr(), rt::va!(c"xy / xy".as_ptr()));
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(formatted_str, formatted_str2);
        rt::check!(_cmp, V8_Fatal, c"formatted_str == formatted_str2");
    }
}

pub static StringsStorageWithIsolate_Format_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_Format_Test_test_info_() {
    *StringsStorageWithIsolate_Format_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6572);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Format".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                86,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_6572::release({
                *t_4.p() = make_unique_fd26();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_Format_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_FormatAndGetShareStorage_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_FormatAndGetShareStorage_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test),
    pub Setup: unsafe fn(
        *mut StringsStorageWithIsolate_FormatAndGetShareStorage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_FormatAndGetShareStorage_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_FormatAndGetShareStorage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_FormatAndGetShareStorage_Test_vtable {
        destroy: StringsStorageWithIsolate_FormatAndGetShareStorage_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_FormatAndGetShareStorage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_FormatAndGetShareStorage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_FormatAndGetShareStorage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_FormatAndGetShareStorage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"xy".as_ptr(),
            allocation_type::kYoung,
        ));
        let stored_str =
            StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str_.op_deref()));
        let formatted_str = StringsStorage::GetFormatted(&raw mut storage, c"%s".as_ptr(), rt::va!(c"xy".as_ptr()));
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(stored_str, formatted_str);
        rt::check!(_cmp, V8_Fatal, c"stored_str == formatted_str");
    }
}

pub static StringsStorageWithIsolate_FormatAndGetShareStorage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_FormatAndGetShareStorage_Test_test_info_() {
    *StringsStorageWithIsolate_FormatAndGetShareStorage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dd64_7dd64);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FormatAndGetShareStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                104,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                104,
            ),
            __Cr_unique_ptr_dd64_7dd64::release({
                *t_4.p() = make_unique_df56();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_FormatAndGetShareStorage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Refcounting_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Refcounting_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_Refcounting_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_Refcounting_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_Refcounting_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_Refcounting_Test_vtable {
        destroy: StringsStorageWithIsolate_Refcounting_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_Refcounting_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_Refcounting_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_Refcounting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_Refcounting_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let a = StringsStorage::GetCopy(&raw mut storage, c"12".as_ptr());
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        let b = StringsStorage::GetCopy(&raw mut storage, c"12".as_ptr());
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(a, b);
        rt::check!(_cmp, V8_Fatal, c"a == b");
        rt::check!(StringsStorage::Release(&raw mut storage, a), V8_Fatal, c"storage.Release(a)");
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        rt::check!(StringsStorage::Release(&raw mut storage, b), V8_Fatal, c"storage.Release(b)");
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 0);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 0");
        let _cmp = CmpEQImpl_i32_usize(0, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"0 == storage.GetStringSize()");
        rt::check!(!StringsStorage::Release(&raw mut storage, c"12".as_ptr()), V8_Fatal, c"!storage.Release(\"12\")");
        // Verify that other constructors refcount as intended.
        let c = StringsStorage::GetFormatted(&raw mut storage, c"%d".as_ptr(), rt::va!(12i32));
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        let d = StringsStorage::GetName(&raw mut storage, 12);
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(c, d);
        rt::check!(_cmp, V8_Fatal, c"c == d");
        rt::check!(StringsStorage::Release(&raw mut storage, c), V8_Fatal, c"storage.Release(c)");
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_i32_usize(2, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"2 == storage.GetStringSize()");
        rt::check!(StringsStorage::Release(&raw mut storage, d), V8_Fatal, c"storage.Release(d)");
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 0);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 0");
        let _cmp = CmpEQImpl_i32_usize(0, StringsStorage::GetStringSize(&raw mut storage));
        rt::check!(_cmp, V8_Fatal, c"0 == storage.GetStringSize()");
        rt::check!(!StringsStorage::Release(&raw mut storage, c"12".as_ptr()), V8_Fatal, c"!storage.Release(\"12\")");
    }
}

pub static StringsStorageWithIsolate_Refcounting_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_Refcounting_Test_test_info_() {
    *StringsStorageWithIsolate_Refcounting_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb33);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Refcounting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                115,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_eb33::release({
                *t_4.p() = make_unique_9f9c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_Refcounting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_InvalidRelease_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_InvalidRelease_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_InvalidRelease_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_InvalidRelease_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_InvalidRelease_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_InvalidRelease_Test_vtable {
        destroy: StringsStorageWithIsolate_InvalidRelease_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_InvalidRelease_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_InvalidRelease_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_InvalidRelease_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_InvalidRelease_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        rt::check!(!StringsStorage::Release(&raw mut storage, c"12".as_ptr()), V8_Fatal, c"!storage.Release(\"12\")");
    }
}

pub static StringsStorageWithIsolate_InvalidRelease_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_InvalidRelease_Test_test_info_() {
    *StringsStorageWithIsolate_InvalidRelease_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7674);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidRelease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                162,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_7674::release({
                *t_4.p() = make_unique_ee9f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_InvalidRelease_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_CopyAndConsShareStorage_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_CopyAndConsShareStorage_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test),
    pub Setup: unsafe fn(
        *mut StringsStorageWithIsolate_CopyAndConsShareStorage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_CopyAndConsShareStorage_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_CopyAndConsShareStorage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_CopyAndConsShareStorage_Test_vtable {
        destroy: StringsStorageWithIsolate_CopyAndConsShareStorage_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_CopyAndConsShareStorage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_CopyAndConsShareStorage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_CopyAndConsShareStorage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_CopyAndConsShareStorage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, (*v8_flags.p()).heap_snapshot_string_limit.value());
        let _storage = rt::guard(&raw mut storage);
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        let copy_str = StringsStorage::GetCopy(&raw mut storage, c"get foo".as_ptr());
        let cons_str =
            StringsStorage::GetConsName(&raw mut storage, c"get ".as_ptr(), Tagged_Name::new_String_(str_.op_deref()));
        let _cmp = CmpEQImpl_usize_i32(StringsStorage::GetStringCountForTesting(&raw const storage), 1);
        rt::check!(_cmp, V8_Fatal, c"storage.GetStringCountForTesting() == 1");
        let _cmp = CmpEQImpl_const_i8_ptr_const_i8_ptr(copy_str, cons_str);
        rt::check!(_cmp, V8_Fatal, c"copy_str == cons_str");
    }
}

pub static StringsStorageWithIsolate_CopyAndConsShareStorage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_CopyAndConsShareStorage_Test_test_info_() {
    *StringsStorageWithIsolate_CopyAndConsShareStorage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8a5);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyAndConsShareStorage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                170,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                170,
            ),
            unique_ptr_c8a5::release({
                *t_4.p() = make_unique_0fff();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_CopyAndConsShareStorage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Truncation_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Truncation_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_Truncation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_Truncation_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_Truncation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_Truncation_Test_vtable {
        destroy: StringsStorageWithIsolate_Truncation_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_Truncation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_Truncation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_Truncation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_Truncation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut storage = rt::room!(StringsStorage);
            StringsStorage::ctor(&raw mut storage, 2);
            let _storage = rt::guard(&raw mut storage);
            let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                    as *mut FactoryBase_Factory,
                c"foobar".as_ptr(),
                allocation_type::kYoung,
            ));
            let stored_str =
                StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str_.op_deref()));
            rt::check!(StringEq(c"fo".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"fo\", stored_str)");
        }
        {
            let mut storage = rt::room!(StringsStorage);
            StringsStorage::ctor(&raw mut storage, 0);
            let _storage_2 = rt::guard(&raw mut storage);
            let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                    as *mut FactoryBase_Factory,
                c"foobar".as_ptr(),
                allocation_type::kYoung,
            ));
            let stored_str =
                StringsStorage::GetName_Tagged_Name(&raw mut storage, Tagged_Name::new_String_(str_.op_deref()));
            rt::check!(StringEq(c"foobar".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"foobar\", stored_str)");
        }
    }
}

pub static StringsStorageWithIsolate_Truncation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_Truncation_Test_test_info_() {
    *StringsStorageWithIsolate_Truncation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_025a_6025a);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Truncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                183,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                183,
            ),
            __Cr_unique_ptr_025a_6025a::release({
                *t_4.p() = __Cr_make_unique_f418_712_8f418();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_Truncation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Untruncated_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorageWithIsolate_Untruncated_Test_vtable {
    pub destroy: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test),
    pub delete: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test),
    pub SetUp: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test),
    pub TearDown: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test),
    pub TestBody: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test),
    pub Setup: unsafe fn(*mut StringsStorageWithIsolate_Untruncated_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsStorageWithIsolate_Untruncated_Test_VTABLE: rt::Const<(
    rt::VTable<StringsStorageWithIsolate_Untruncated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsStorageWithIsolate_Untruncated_Test_vtable {
        destroy: StringsStorageWithIsolate_Untruncated_Test::dtor,
        delete: |p0| unsafe {
            StringsStorageWithIsolate_Untruncated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsStorageWithIsolate_Untruncated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsStorageWithIsolate_Untruncated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const StringsStorageWithIsolate_Untruncated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut storage = rt::room!(StringsStorage);
        StringsStorage::ctor(&raw mut storage, 2);
        let _storage = rt::guard(&raw mut storage);
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            c"foobar".as_ptr(),
            allocation_type::kYoung,
        ));
        let stored_str = StringsStorage::GetUntruncated(&raw mut storage, str_.op_deref());
        rt::check!(StringEq(c"foobar".as_ptr(), stored_str), V8_Fatal, c"StringEq(\"foobar\", stored_str)");
    }
}

pub static StringsStorageWithIsolate_Untruncated_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsStorageWithIsolate_Untruncated_Test_test_info_() {
    *StringsStorageWithIsolate_Untruncated_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6c65_c6c65);
        string::ctor_0(t_1.p(), c"StringsStorageWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Untruncated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                201,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/profiler/strings-storage-unittest.cc".as_ptr(),
                201,
            ),
            __Cr_unique_ptr_6c65_c6c65::release({
                *t_4.p() = make_unique_c8fa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsStorageWithIsolate_Untruncated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

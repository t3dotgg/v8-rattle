// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/base/double-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_417b_e417b, __Cr_unique_ptr_8736_f8736, make_unique_T_712, unique_ptr_150c, unique_ptr_25b0,
    unique_ptr_2de7, unique_ptr_5b6a, unique_ptr_5c4b, unique_ptr_6350, unique_ptr_e20d,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpGTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::diy_fp::DiyFp;
use crate::src::base::numbers::double::Double;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_Uint64Conversions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_Uint64Conversions_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_Uint64Conversions_Test),
    pub delete: unsafe fn(*mut DoubleTest_Uint64Conversions_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_Uint64Conversions_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_Uint64Conversions_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_Uint64Conversions_Test),
    pub Setup: unsafe fn(*mut DoubleTest_Uint64Conversions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_Uint64Conversions_Test_VTABLE: rt::Const<
    (rt::VTable<DoubleTest_Uint64Conversions_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleTest_Uint64Conversions_Test_vtable {
        destroy: DoubleTest_Uint64Conversions_Test::dtor,
        delete: |p0| unsafe {
            DoubleTest_Uint64Conversions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleTest_Uint64Conversions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleTest_Uint64Conversions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_Uint64Conversions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Start by checking the byte-order.
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let _cmp = CmpEQImpl_f64_f64(3512700564088504e-318, Double::new_usize(ordered).value());
        rt::check!(_cmp, V8_Fatal, c"3512700564088504e-318 == Double(ordered).value()");
        let min_double64: usize = 1;
        let _cmp = CmpEQImpl_f64_f64(5e-324, Double::new_usize(min_double64).value());
        rt::check!(_cmp, V8_Fatal, c"5e-324 == Double(min_double64).value()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        let _cmp = CmpEQImpl_f64_f64(f64::MAX, Double::new_usize(max_double64).value());
        rt::check!(_cmp, V8_Fatal, c"1.7976931348623157e308 == Double(max_double64).value()");
    }
}

pub static DoubleTest_Uint64Conversions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_Uint64Conversions_Test_test_info_() {
    *DoubleTest_Uint64Conversions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2de7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Uint64Conversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_2de7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_Uint64Conversions_Test>>(TestFactoryImpl::<
                    DoubleTest_Uint64Conversions_Test,
                >::internal_new_7ed4a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_Uint64Conversions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_AsDiyFp_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_AsDiyFp_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_AsDiyFp_Test),
    pub delete: unsafe fn(*mut DoubleTest_AsDiyFp_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_AsDiyFp_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_AsDiyFp_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_AsDiyFp_Test),
    pub Setup: unsafe fn(*mut DoubleTest_AsDiyFp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_AsDiyFp_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_AsDiyFp_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_AsDiyFp_Test_vtable {
            destroy: DoubleTest_AsDiyFp_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_AsDiyFp_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_AsDiyFp_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_AsDiyFp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_AsDiyFp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let mut diy_fp = Double::new_usize(ordered).AsDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x12 - 0x3FF - 52, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"0x12 - 0x3FF - 52 == diy_fp.e()");
        // The 52 mantissa bits, plus the implicit 1 in bit 52 as a UINT64.
        // NOLINT
        rt::check!(0x0013_4567_89AB_CDEF == diy_fp.f(), V8_Fatal, c"0x0013'4567'89AB'CDEF == diy_fp.f()");
        let min_double64: usize = 1;
        diy_fp = Double::new_usize(min_double64).AsDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-0x3FF - 52 + 1, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"-0x3FF - 52 + 1 == diy_fp.e()");
        // This is a denormal; so no hidden bit.
        let _cmp = CmpEQImpl_i32_usize(1, diy_fp.f());
        rt::check!(_cmp, V8_Fatal, c"1 == diy_fp.f()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::new_usize(max_double64).AsDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7FE - 0x3FF - 52, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"0x7FE - 0x3FF - 52 == diy_fp.e()");
        // NOLINT
        rt::check!(0x001F_FFFF_FFFF_FFFF == diy_fp.f(), V8_Fatal, c"0x001F'FFFF'FFFF'FFFF == diy_fp.f()");
    }
}

pub static DoubleTest_AsDiyFp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_AsDiyFp_Test_test_info_() {
    *DoubleTest_AsDiyFp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8736_f8736);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsDiyFp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                54,
            ),
            __Cr_unique_ptr_8736_f8736::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_AsDiyFp_Test>>(TestFactoryImpl::<
                    DoubleTest_AsDiyFp_Test,
                >::internal_new_08f98(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_AsDiyFp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_AsNormalizedDiyFp_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_AsNormalizedDiyFp_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test),
    pub delete: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test),
    pub Setup: unsafe fn(*mut DoubleTest_AsNormalizedDiyFp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_AsNormalizedDiyFp_Test_VTABLE: rt::Const<
    (rt::VTable<DoubleTest_AsNormalizedDiyFp_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleTest_AsNormalizedDiyFp_Test_vtable {
        destroy: DoubleTest_AsNormalizedDiyFp_Test::dtor,
        delete: |p0| unsafe {
            DoubleTest_AsNormalizedDiyFp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleTest_AsNormalizedDiyFp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleTest_AsNormalizedDiyFp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_AsNormalizedDiyFp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let mut diy_fp = Double::new_usize(ordered).AsNormalizedDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x12 - 0x3FF - 52 - 11, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"0x12 - 0x3FF - 52 - 11 == diy_fp.e()");
        // NOLINT
        rt::check!(
            0x0013_4567_89AB_CDEF << 11 == diy_fp.f(),
            V8_Fatal,
            c"(uint64_t{0x0013'4567'89AB'CDEF} << 11) == diy_fp.f()"
        );
        let min_double64: usize = 1;
        diy_fp = Double::new_usize(min_double64).AsNormalizedDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-0x3FF - 52 + 1 - 63, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"-0x3FF - 52 + 1 - 63 == diy_fp.e()");
        // This is a denormal; so no hidden bit.
        // NOLINT
        rt::check!(0x8000_0000_0000_0000 == diy_fp.f(), V8_Fatal, c"0x8000'0000'0000'0000 == diy_fp.f()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::new_usize(max_double64).AsNormalizedDiyFp();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0x7FE - 0x3FF - 52 - 11, diy_fp.e());
        rt::check!(_cmp, V8_Fatal, c"0x7FE - 0x3FF - 52 - 11 == diy_fp.e()");
        rt::check!(
            0x001F_FFFF_FFFF_FFFF << 11 == diy_fp.f(),
            V8_Fatal,
            c"(uint64_t{0x001F'FFFF'FFFF'FFFF} << 11) == diy_fp.f()"
        );
    }
}

pub static DoubleTest_AsNormalizedDiyFp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_AsNormalizedDiyFp_Test_test_info_() {
    *DoubleTest_AsNormalizedDiyFp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_417b_e417b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsNormalizedDiyFp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                73,
            ),
            __Cr_unique_ptr_417b_e417b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_AsNormalizedDiyFp_Test>>(TestFactoryImpl::<
                    DoubleTest_AsNormalizedDiyFp_Test,
                >::internal_new_e50f0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_AsNormalizedDiyFp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsDenormal_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsDenormal_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_IsDenormal_Test),
    pub delete: unsafe fn(*mut DoubleTest_IsDenormal_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_IsDenormal_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_IsDenormal_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_IsDenormal_Test),
    pub Setup: unsafe fn(*mut DoubleTest_IsDenormal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_IsDenormal_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_IsDenormal_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_IsDenormal_Test_vtable {
            destroy: DoubleTest_IsDenormal_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_IsDenormal_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_IsDenormal_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_IsDenormal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_IsDenormal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let min_double64: usize = 1;
        rt::check!(Double::new_usize(min_double64).IsDenormal(), V8_Fatal, c"Double(min_double64).IsDenormal()");
        let mut bits: usize = 0x000F_FFFF_FFFF_FFFF;
        rt::check!(Double::new_usize(bits).IsDenormal(), V8_Fatal, c"Double(bits).IsDenormal()");
        bits = 0x0010_0000_0000_0000;
        rt::check!(!Double::new_usize(bits).IsDenormal(), V8_Fatal, c"!Double(bits).IsDenormal()");
    }
}

pub static DoubleTest_IsDenormal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_IsDenormal_Test_test_info_() {
    *DoubleTest_IsDenormal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_150c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsDenormal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_150c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DoubleTest_IsDenormal_Test>>(TestFactoryImpl::<
                        DoubleTest_IsDenormal_Test,
                    >::internal_new_fcf2fbe417d9f60f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_IsDenormal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsSpecial_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsSpecial_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_IsSpecial_Test),
    pub delete: unsafe fn(*mut DoubleTest_IsSpecial_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_IsSpecial_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_IsSpecial_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_IsSpecial_Test),
    pub Setup: unsafe fn(*mut DoubleTest_IsSpecial_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_IsSpecial_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_IsSpecial_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_IsSpecial_Test_vtable {
            destroy: DoubleTest_IsSpecial_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_IsSpecial_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_IsSpecial_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_IsSpecial_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_IsSpecial_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(Double::new(f64::INFINITY).IsSpecial(), V8_Fatal, c"Double(V8_INFINITY).IsSpecial()");
        rt::check!(Double::new(-f64::INFINITY).IsSpecial(), V8_Fatal, c"Double(-V8_INFINITY).IsSpecial()");
        rt::check!(
            Double::new(f64::NAN).IsSpecial(),
            V8_Fatal,
            c"Double(std::numeric_limits<double>::quiet_NaN()).IsSpecial()"
        );
        let bits: usize = 0xFFF1_2345_0000_0000;
        rt::check!(Double::new_usize(bits).IsSpecial(), V8_Fatal, c"Double(bits).IsSpecial()");
        // Denormals are not special:
        rt::check!(!Double::new(5e-324).IsSpecial(), V8_Fatal, c"!Double(5e-324).IsSpecial()");
        rt::check!(!Double::new(-5e-324).IsSpecial(), V8_Fatal, c"!Double(-5e-324).IsSpecial()");
        // And some random numbers:
        rt::check!(!Double::new(0.0).IsSpecial(), V8_Fatal, c"!Double(0.0).IsSpecial()");
        rt::check!(!Double::new(-0.0).IsSpecial(), V8_Fatal, c"!Double(-0.0).IsSpecial()");
        rt::check!(!Double::new(1.0).IsSpecial(), V8_Fatal, c"!Double(1.0).IsSpecial()");
        rt::check!(!Double::new(-1.0).IsSpecial(), V8_Fatal, c"!Double(-1.0).IsSpecial()");
        rt::check!(!Double::new(1000000.0).IsSpecial(), V8_Fatal, c"!Double(1000000.0).IsSpecial()");
        rt::check!(!Double::new(-1000000.0).IsSpecial(), V8_Fatal, c"!Double(-1000000.0).IsSpecial()");
        rt::check!(!Double::new(1e23).IsSpecial(), V8_Fatal, c"!Double(1e23).IsSpecial()");
        rt::check!(!Double::new(-1e23).IsSpecial(), V8_Fatal, c"!Double(-1e23).IsSpecial()");
        rt::check!(!Double::new(f64::MAX).IsSpecial(), V8_Fatal, c"!Double(1.7976931348623157e308).IsSpecial()");
        rt::check!(!Double::new(-f64::MAX).IsSpecial(), V8_Fatal, c"!Double(-1.7976931348623157e308).IsSpecial()");
    }
}

pub static DoubleTest_IsSpecial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_IsSpecial_Test_test_info_() {
    *DoubleTest_IsSpecial_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e20d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsSpecial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_e20d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_IsSpecial_Test>>(TestFactoryImpl::<
                    DoubleTest_IsSpecial_Test,
                >::internal_new_d0355(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_IsSpecial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsInfinite_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_IsInfinite_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_IsInfinite_Test),
    pub delete: unsafe fn(*mut DoubleTest_IsInfinite_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_IsInfinite_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_IsInfinite_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_IsInfinite_Test),
    pub Setup: unsafe fn(*mut DoubleTest_IsInfinite_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_IsInfinite_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_IsInfinite_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_IsInfinite_Test_vtable {
            destroy: DoubleTest_IsInfinite_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_IsInfinite_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_IsInfinite_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_IsInfinite_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_IsInfinite_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(Double::new(f64::INFINITY).IsInfinite(), V8_Fatal, c"Double(V8_INFINITY).IsInfinite()");
        rt::check!(Double::new(-f64::INFINITY).IsInfinite(), V8_Fatal, c"Double(-V8_INFINITY).IsInfinite()");
        rt::check!(
            !Double::new(f64::NAN).IsInfinite(),
            V8_Fatal,
            c"!Double(std::numeric_limits<double>::quiet_NaN()).IsInfinite()"
        );
        rt::check!(!Double::new(0.0).IsInfinite(), V8_Fatal, c"!Double(0.0).IsInfinite()");
        rt::check!(!Double::new(-0.0).IsInfinite(), V8_Fatal, c"!Double(-0.0).IsInfinite()");
        rt::check!(!Double::new(1.0).IsInfinite(), V8_Fatal, c"!Double(1.0).IsInfinite()");
        rt::check!(!Double::new(-1.0).IsInfinite(), V8_Fatal, c"!Double(-1.0).IsInfinite()");
        let min_double64: usize = 1;
        rt::check!(!Double::new_usize(min_double64).IsInfinite(), V8_Fatal, c"!Double(min_double64).IsInfinite()");
    }
}

pub static DoubleTest_IsInfinite_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_IsInfinite_Test_test_info_() {
    *DoubleTest_IsInfinite_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b6a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsInfinite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_5b6a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_IsInfinite_Test>>(TestFactoryImpl::<
                    DoubleTest_IsInfinite_Test,
                >::internal_new_d8cc1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_IsInfinite_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_Sign_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_Sign_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_Sign_Test),
    pub delete: unsafe fn(*mut DoubleTest_Sign_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_Sign_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_Sign_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_Sign_Test),
    pub Setup: unsafe fn(*mut DoubleTest_Sign_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_Sign_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_Sign_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_Sign_Test_vtable {
            destroy: DoubleTest_Sign_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_Sign_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_Sign_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_Sign_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_Sign_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Double::new(1.0).Sign());
        rt::check!(_cmp, V8_Fatal, c"1 == Double(1.0).Sign()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Double::new(f64::INFINITY).Sign());
        rt::check!(_cmp, V8_Fatal, c"1 == Double(std::numeric_limits<double>::infinity()).Sign()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, Double::new(-f64::INFINITY).Sign());
        rt::check!(_cmp, V8_Fatal, c"-1 == Double(-std::numeric_limits<double>::infinity()).Sign()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Double::new(0.0).Sign());
        rt::check!(_cmp, V8_Fatal, c"1 == Double(0.0).Sign()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, Double::new(-0.0).Sign());
        rt::check!(_cmp, V8_Fatal, c"-1 == Double(-0.0).Sign()");
        let min_double64: usize = 1;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Double::new_usize(min_double64).Sign());
        rt::check!(_cmp, V8_Fatal, c"1 == Double(min_double64).Sign()");
    }
}

pub static DoubleTest_Sign_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_Sign_Test_test_info_() {
    *DoubleTest_Sign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c4b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Sign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_5c4b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_Sign_Test>>(TestFactoryImpl::<
                    DoubleTest_Sign_Test,
                >::internal_new_5e0ed(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_Sign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_NormalizedBoundaries_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_NormalizedBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test),
    pub delete: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test),
    pub Setup: unsafe fn(*mut DoubleTest_NormalizedBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_NormalizedBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleTest_NormalizedBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleTest_NormalizedBoundaries_Test_vtable {
        destroy: DoubleTest_NormalizedBoundaries_Test::dtor,
        delete: |p0| unsafe {
            DoubleTest_NormalizedBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleTest_NormalizedBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleTest_NormalizedBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_NormalizedBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut boundary_plus = DiyFp::new();
        let mut boundary_minus = DiyFp::new();
        let mut diy_fp = Double::new(1.5).AsNormalizedDiyFp();
        Double::new(1.5).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        // 1.5 does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        rt::check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        rt::check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
        diy_fp = Double::new(1.0).AsNormalizedDiyFp();
        Double::new(1.0).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        // 1.0 does have a significand of the form 2^p (for some p).
        // Therefore its lower boundary is twice as close as the upper boundary.
        let _cmp = CmpGTImpl_usize_usize(
            boundary_plus.f().wrapping_sub(diy_fp.f()),
            diy_fp.f().wrapping_sub(boundary_minus.f()),
        );
        rt::check!(_cmp, V8_Fatal, c"boundary_plus.f() - diy_fp.f() > diy_fp.f() - boundary_minus.f()");
        rt::check!(
            (1i32 << 9) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(1 << 9) == diy_fp.f() - boundary_minus.f()"
        );
        rt::check!(
            (1i32 << 10) as usize == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"(1 << 10) == boundary_plus.f() - diy_fp.f()"
        );
        let min_double64: usize = 1;
        diy_fp = Double::new_usize(min_double64).AsNormalizedDiyFp();
        Double::new_usize(min_double64).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        // min-value does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        rt::check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        // Denormals have their boundaries much closer.
        rt::check!(
            1 << 62 == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(static_cast<uint64_t>(1) << 62) == diy_fp.f() - boundary_minus.f()"
        );
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        diy_fp = Double::new_usize(smallest_normal64).AsNormalizedDiyFp();
        Double::new_usize(smallest_normal64).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        // Even though the significand is of the form 2^p (for some p), its boundaries
        // are at the same distance. (This is the only exception).
        rt::check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        rt::check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        diy_fp = Double::new_usize(largest_denormal64).AsNormalizedDiyFp();
        Double::new_usize(largest_denormal64).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        rt::check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        rt::check!(
            (1i32 << 11) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(1 << 11) == diy_fp.f() - boundary_minus.f()"
        );
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::new_usize(max_double64).AsNormalizedDiyFp();
        Double::new_usize(max_double64).NormalizedBoundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_minus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_minus.e()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(diy_fp.e(), boundary_plus.e());
        rt::check!(_cmp, V8_Fatal, c"diy_fp.e() == boundary_plus.e()");
        // max-value does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        rt::check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            V8_Fatal,
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        rt::check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            V8_Fatal,
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
    }
}

pub static DoubleTest_NormalizedBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_NormalizedBoundaries_Test_test_info_() {
    *DoubleTest_NormalizedBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6350);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NormalizedBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_6350::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DoubleTest_NormalizedBoundaries_Test>>(TestFactoryImpl::<
                        DoubleTest_NormalizedBoundaries_Test,
                    >::internal_new_65c2d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_NormalizedBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_NextDouble_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTest_NextDouble_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleTest_NextDouble_Test),
    pub delete: unsafe fn(*mut DoubleTest_NextDouble_Test),
    pub SetUp: unsafe fn(*mut DoubleTest_NextDouble_Test),
    pub TearDown: unsafe fn(*mut DoubleTest_NextDouble_Test),
    pub TestBody: unsafe fn(*mut DoubleTest_NextDouble_Test),
    pub Setup: unsafe fn(*mut DoubleTest_NextDouble_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleTest_NextDouble_Test_VTABLE: rt::Const<(rt::VTable<DoubleTest_NextDouble_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTest_NextDouble_Test_vtable {
            destroy: DoubleTest_NextDouble_Test::dtor,
            delete: |p0| unsafe {
                DoubleTest_NextDouble_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DoubleTest_NextDouble_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleTest_NextDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DoubleTest_NextDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(4e-324, Double::new(0.0).NextDouble());
        rt::check!(_cmp, V8_Fatal, c"4e-324 == Double(0.0).NextDouble()");
        let _cmp = CmpEQImpl_f64_f64(0.0, Double::new(-0.0).NextDouble());
        rt::check!(_cmp, V8_Fatal, c"0.0 == Double(-0.0).NextDouble()");
        let _cmp = CmpEQImpl_f64_f64(-0.0, Double::new(-4e-324).NextDouble());
        rt::check!(_cmp, V8_Fatal, c"-0.0 == Double(-4e-324).NextDouble()");
        let d0 = Double::new(-4e-324);
        let d1 = Double::new(d0.NextDouble());
        let d2 = Double::new(d1.NextDouble());
        let _cmp = CmpEQImpl_f64_f64(-0.0, d1.value());
        rt::check!(_cmp, V8_Fatal, c"-0.0 == d1.value()");
        let _cmp = CmpEQImpl_f64_f64(0.0, d2.value());
        rt::check!(_cmp, V8_Fatal, c"0.0 == d2.value()");
        let _cmp = CmpEQImpl_f64_f64(4e-324, d2.NextDouble());
        rt::check!(_cmp, V8_Fatal, c"4e-324 == d2.NextDouble()");
        let _cmp = CmpEQImpl_f64_f64(-f64::MAX, Double::new(-f64::INFINITY).NextDouble());
        rt::check!(
            _cmp,
            V8_Fatal,
            c"-1.7976931348623157e308 == Double(-std::numeric_limits<double>::infinity()).NextDouble()"
        );
        let _cmp = CmpEQImpl_f64_f64(f64::INFINITY, Double::new_usize(0x7FEF_FFFF_FFFF_FFFF).NextDouble());
        rt::check!(
            _cmp,
            V8_Fatal,
            c"std::numeric_limits<double>::infinity() == Double(uint64_t{0x7FEF'FFFF'FFFF'FFFF}).NextDouble()"
        );
    }
}

pub static DoubleTest_NextDouble_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleTest_NextDouble_Test_test_info_() {
    *DoubleTest_NextDouble_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NextDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_25b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleTest_NextDouble_Test>>(TestFactoryImpl::<
                    DoubleTest_NextDouble_Test,
                >::internal_new_b9826(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTest_NextDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

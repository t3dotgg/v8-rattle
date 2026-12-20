// Copyright 2008 the V8 project authors. All rights reserved.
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
// From test/unittests/base/hashmap-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::hashmap::{DefaultAllocationPolicy, HashMap, TemplateHashMapImpl_void_ptr_9936};
use crate::src::base::logging::{CmpEQImpl_void_ptr_void_ptr, V8_Fatal};
use crate::src::copies::base::logging::{CmpEQImpl_u32_u32, CmpNEImpl_i32_i32};
use crate::src::copies::base::overflowing_math::{AddWithWraparound_i32, MulWithWraparound_i32};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_u32_f64;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{__Cr_make_unique_462a_712_e462a, unique_ptr_89f8};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GetTypeId_Test, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntSet {
    pub hash_: Option<unsafe fn(u32) -> u32>,
    pub map_: HashMap,
}

impl rt::Destroy for IntSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut IntSet) { IntSet::dtor(this) }
}

impl IntSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashMap::dtor(&raw mut (*this).map_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, hash: Option<unsafe fn(u32) -> u32>) {
        (*this).hash_ = hash;
        HashMap::ctor(
            &raw mut (*this).map_,
            TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, x: i32) {
        let _cmp = CmpNEImpl_i32_i32(0, x);
        rt::check!(_cmp, V8_Fatal, c"0 != x");
        let p = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
            &raw mut (*this).map_.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash_)(x as u32),
        );
        rt::check!(!p.is_null(), V8_Fatal, c"(p) != nullptr");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(x as usize as *mut rt::c_void, (*p).key);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(x) == p->key");
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: i32) {
        let _cmp = CmpNEImpl_i32_i32(0, x);
        rt::check!(_cmp, V8_Fatal, c"0 != x");
        TemplateHashMapImpl_void_ptr_9936::Remove_void_ptr_ref(
            &raw mut (*this).map_.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash_)(x as u32),
        );
    }

    #[inline]
    pub unsafe fn Present(this: *mut Self, x: i32) -> bool {
        let p = TemplateHashMapImpl_void_ptr_9936::Lookup(
            &raw const (*this).map_.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash_)(x as u32),
        );
        if !p.is_null() {
            let _cmp = CmpEQImpl_void_ptr_void_ptr(x as usize as *mut rt::c_void, (*p).key);
            rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(x) == p->key");
        }
        !p.is_null()
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) { TemplateHashMapImpl_void_ptr_9936::Clear(&raw mut (*this).map_.base); }

    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let mut p = TemplateHashMapImpl_void_ptr_9936::Start(&raw const (*this).map_.base);
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = TemplateHashMapImpl_void_ptr_9936::Next(&raw const (*this).map_.base, p);
        }
        let _cmp =
            CmpEQImpl_u32_f64(TemplateHashMapImpl_void_ptr_9936::occupancy(&raw const (*this).map_.base), count as f64);
        rt::check!(_cmp, V8_Fatal, c"map_.occupancy() == static_cast<double>(count)");
        count
    }
}

pub unsafe fn Hash(key: u32) -> u32 { 23 }

pub unsafe fn CollisionHash(key: u32) -> u32 { key & 3 }

pub unsafe fn TestSet(hash: Option<unsafe fn(u32) -> u32>, size: i32) {
    let mut set = rt::room!(IntSet);
    IntSet::ctor(&raw mut set, hash);
    let _set = rt::guard(&raw mut set);
    let _cmp = CmpEQImpl_u32_u32(0, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"0u == set.occupancy()");
    IntSet::Insert(&raw mut set, 1);
    IntSet::Insert(&raw mut set, 2);
    IntSet::Insert(&raw mut set, 3);
    let _cmp = CmpEQImpl_u32_u32(3, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"3u == set.occupancy()");
    IntSet::Insert(&raw mut set, 2);
    IntSet::Insert(&raw mut set, 3);
    let _cmp = CmpEQImpl_u32_u32(3, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"3u == set.occupancy()");
    rt::check!(IntSet::Present(&raw mut set, 1), V8_Fatal, c"set.Present(1)");
    rt::check!(IntSet::Present(&raw mut set, 2), V8_Fatal, c"set.Present(2)");
    rt::check!(IntSet::Present(&raw mut set, 3), V8_Fatal, c"set.Present(3)");
    rt::check!(!IntSet::Present(&raw mut set, 4), V8_Fatal, c"!set.Present(4)");
    let _cmp = CmpEQImpl_u32_u32(3, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"3u == set.occupancy()");
    IntSet::Remove(&raw mut set, 1);
    rt::check!(!IntSet::Present(&raw mut set, 1), V8_Fatal, c"!set.Present(1)");
    rt::check!(IntSet::Present(&raw mut set, 2), V8_Fatal, c"set.Present(2)");
    rt::check!(IntSet::Present(&raw mut set, 3), V8_Fatal, c"set.Present(3)");
    let _cmp = CmpEQImpl_u32_u32(2, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"2u == set.occupancy()");
    IntSet::Remove(&raw mut set, 3);
    rt::check!(!IntSet::Present(&raw mut set, 1), V8_Fatal, c"!set.Present(1)");
    rt::check!(IntSet::Present(&raw mut set, 2), V8_Fatal, c"set.Present(2)");
    rt::check!(!IntSet::Present(&raw mut set, 3), V8_Fatal, c"!set.Present(3)");
    let _cmp = CmpEQImpl_u32_u32(1, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"1u == set.occupancy()");
    IntSet::Clear(&raw mut set);
    let _cmp = CmpEQImpl_u32_u32(0, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"0u == set.occupancy()");
    // Insert a long series of values.
    let start: i32 = 453;
    let factor: i32 = 13;
    let offset: i32 = 7;
    let n = size as u32;
    let mut x = start;
    for i in 0..n {
        let _cmp = CmpEQImpl_u32_f64(i, IntSet::occupancy(&raw const set) as f64);
        rt::check!(_cmp, V8_Fatal, c"i == static_cast<double>(set.occupancy())");
        IntSet::Insert(&raw mut set, x);
        x = AddWithWraparound_i32(MulWithWraparound_i32(x, factor), offset);
    }
    let _cmp = CmpEQImpl_u32_f64(n, IntSet::occupancy(&raw const set) as f64);
    rt::check!(_cmp, V8_Fatal, c"n == static_cast<double>(set.occupancy())");
    // Verify the same sequence of values.
    x = start;
    for _ in 0..n {
        rt::check!(IntSet::Present(&raw mut set, x), V8_Fatal, c"set.Present(x)");
        x = AddWithWraparound_i32(MulWithWraparound_i32(x, factor), offset);
    }
    let _cmp = CmpEQImpl_u32_f64(n, IntSet::occupancy(&raw const set) as f64);
    rt::check!(_cmp, V8_Fatal, c"n == static_cast<double>(set.occupancy())");
    // Remove all these values.
    x = start;
    for i in 0..n {
        let _cmp = CmpEQImpl_u32_f64(n.wrapping_sub(i), IntSet::occupancy(&raw const set) as f64);
        rt::check!(_cmp, V8_Fatal, c"n - i == static_cast<double>(set.occupancy())");
        rt::check!(IntSet::Present(&raw mut set, x), V8_Fatal, c"set.Present(x)");
        IntSet::Remove(&raw mut set, x);
        rt::check!(!IntSet::Present(&raw mut set, x), V8_Fatal, c"!set.Present(x)");
        x = AddWithWraparound_i32(MulWithWraparound_i32(x, factor), offset);
        // Verify the expected values are still there.
        let mut y = start;
        for j in 0..n {
            if j <= i {
                rt::check!(!IntSet::Present(&raw mut set, y), V8_Fatal, c"!set.Present(y)");
            } else {
                rt::check!(IntSet::Present(&raw mut set, y), V8_Fatal, c"set.Present(y)");
            }
            y = AddWithWraparound_i32(MulWithWraparound_i32(y, factor), offset);
        }
    }
    let _cmp = CmpEQImpl_u32_u32(0, IntSet::occupancy(&raw const set));
    rt::check!(_cmp, V8_Fatal, c"0u == set.occupancy()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashmapTest_HashSet_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashmapTest_HashSet_Test_vtable {
    pub destroy: unsafe fn(*mut HashmapTest_HashSet_Test),
    pub delete: unsafe fn(*mut HashmapTest_HashSet_Test),
    pub SetUp: unsafe fn(*mut HashmapTest_HashSet_Test),
    pub TearDown: unsafe fn(*mut HashmapTest_HashSet_Test),
    pub TestBody: unsafe fn(*mut HashmapTest_HashSet_Test),
    pub Setup: unsafe fn(*mut HashmapTest_HashSet_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashmapTest_HashSet_Test_VTABLE: rt::Const<(rt::VTable<HashmapTest_HashSet_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashmapTest_HashSet_Test_vtable {
            destroy: HashmapTest_HashSet_Test::dtor,
            delete: |p0| unsafe {
                HashmapTest_HashSet_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashmapTest_HashSet_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashmapTest_HashSet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashmapTest_HashSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestSet(Some(Hash), 100);
        TestSet(Some(CollisionHash), 50);
    }
}

pub static HashmapTest_HashSet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashmapTest_HashSet_Test_test_info_() {
    *HashmapTest_HashSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89f8);
        string::ctor_0(t_1.p(), c"HashmapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(), 168),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_89f8::release({
                *t_4.p() = __Cr_make_unique_462a_712_e462a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashmapTest_HashSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

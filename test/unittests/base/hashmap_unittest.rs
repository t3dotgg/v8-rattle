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

use crate::lib::memory::{UniquePtrHashmapTestHashSetTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, PointerTemplateHashMapImpl,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::{check, check_eq_2, cmp_eq_impl_void, v8_fatal};
use crate::src::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::src::copies::base::logging::cmp_ne_impl_i32;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_u32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntSet {
    pub hash: Option<unsafe fn(u32) -> u32>,
    pub map: PointerTemplateHashMapImpl<
        DefaultAllocationPolicy,
        TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    >,
}

impl IntSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::destroy(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, hash: Option<unsafe fn(u32) -> u32>) {
        (*this).hash = hash;
        PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::construct(&raw mut (*this).map, DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, x: i32) {
        // 0 corresponds to (void*)nullptr - illegal key value
        let _cmp = cmp_ne_impl_i32(0, x);
        rt::check!(_cmp, v8_fatal, c"0 != x");
        let p = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).map.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash)(x as u32),
        );
        // insert is set!
        rt::check!(!p.is_null(), v8_fatal, c"(p) != nullptr");
        let _cmp = cmp_eq_impl_void(x as usize as *mut rt::c_void, (*p).key);
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(x) == p->key");
        // we don't care about p->value
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, x: i32) {
        // 0 corresponds to (void*)nullptr - illegal key value
        let _cmp = cmp_ne_impl_i32(0, x);
        rt::check!(_cmp, v8_fatal, c"0 != x");
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &raw mut (*this).map.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash)(x as u32),
        );
    }

    #[inline]
    pub unsafe fn present(this: *mut Self, x: i32) -> bool {
        let p = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).map.base,
            &(x as usize as *mut rt::c_void),
            rt::known((*this).hash)(x as u32),
        );
        if !p.is_null() {
            let _cmp = cmp_eq_impl_void(x as usize as *mut rt::c_void, (*p).key);
            rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(x) == p->key");
        }
        !p.is_null()
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::clear_2(&raw mut (*this).map.base);
    }

    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let mut p = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::start_void(
            &raw const (*this).map.base,
        );
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::next(
                &raw const (*this).map.base,
                p,
            );
        }
        let _cmp = cmp_eq_impl_u32(
            TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::occupancy_2(
                &raw const (*this).map.base,
            ),
            count as f64,
        );
        rt::check!(_cmp, v8_fatal, c"map_.occupancy() == static_cast<double>(count)");
        count
    }
}

impl rt::Destroy for IntSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut IntSet) { IntSet::destroy(this) }
}

pub unsafe fn hash(key: u32) -> u32 { 23 }

pub unsafe fn collision_hash(key: u32) -> u32 { key & 3 }

pub unsafe fn test_set(hash: Option<unsafe fn(u32) -> u32>, size: i32) {
    rt::object!(set = IntSet::construct(hash));
    check_eq_2!(0, IntSet::occupancy(set), c"0u == set.occupancy()");
    IntSet::insert(set, 1);
    IntSet::insert(set, 2);
    IntSet::insert(set, 3);
    check_eq_2!(3, IntSet::occupancy(set), c"3u == set.occupancy()");
    IntSet::insert(set, 2);
    IntSet::insert(set, 3);
    check_eq_2!(3, IntSet::occupancy(set), c"3u == set.occupancy()");
    check!(IntSet::present(set, 1), c"set.Present(1)");
    check!(IntSet::present(set, 2), c"set.Present(2)");
    check!(IntSet::present(set, 3), c"set.Present(3)");
    check!(!IntSet::present(set, 4), c"!set.Present(4)");
    check_eq_2!(3, IntSet::occupancy(set), c"3u == set.occupancy()");
    IntSet::remove(set, 1);
    check!(!IntSet::present(set, 1), c"!set.Present(1)");
    check!(IntSet::present(set, 2), c"set.Present(2)");
    check!(IntSet::present(set, 3), c"set.Present(3)");
    check_eq_2!(2, IntSet::occupancy(set), c"2u == set.occupancy()");
    IntSet::remove(set, 3);
    check!(!IntSet::present(set, 1), c"!set.Present(1)");
    check!(IntSet::present(set, 2), c"set.Present(2)");
    check!(!IntSet::present(set, 3), c"!set.Present(3)");
    check_eq_2!(1, IntSet::occupancy(set), c"1u == set.occupancy()");
    IntSet::clear(set);
    check_eq_2!(0, IntSet::occupancy(set), c"0u == set.occupancy()");
    // Insert a long series of values.
    let start: i32 = 453;
    let factor: i32 = 13;
    let offset: i32 = 7;
    let n = size as u32;
    let mut x = start;
    for i in 0..n {
        let _cmp = cmp_eq_impl_u32(i, IntSet::occupancy(set) as f64);
        rt::check!(_cmp, v8_fatal, c"i == static_cast<double>(set.occupancy())");
        IntSet::insert(set, x);
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
    }
    let _cmp = cmp_eq_impl_u32(n, IntSet::occupancy(set) as f64);
    rt::check!(_cmp, v8_fatal, c"n == static_cast<double>(set.occupancy())");
    // Verify the same sequence of values.
    x = start;
    for _ in 0..n {
        check!(IntSet::present(set, x), c"set.Present(x)");
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
    }
    let _cmp = cmp_eq_impl_u32(n, IntSet::occupancy(set) as f64);
    rt::check!(_cmp, v8_fatal, c"n == static_cast<double>(set.occupancy())");
    // Remove all these values.
    x = start;
    for i in 0..n {
        let _cmp = cmp_eq_impl_u32(n.wrapping_sub(i), IntSet::occupancy(set) as f64);
        rt::check!(_cmp, v8_fatal, c"n - i == static_cast<double>(set.occupancy())");
        check!(IntSet::present(set, x), c"set.Present(x)");
        IntSet::remove(set, x);
        check!(!IntSet::present(set, x), c"!set.Present(x)");
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
        // Verify the expected values are still there.
        let mut y = start;
        for j in 0..n {
            if j <= i {
                check!(!IntSet::present(set, y), c"!set.Present(y)");
            } else {
                check!(IntSet::present(set, y), c"set.Present(y)");
            }
            y = add_with_wraparound(mul_with_wraparound_i32(y, factor), offset);
        }
    }
    check_eq_2!(0, IntSet::occupancy(set), c"0u == set.occupancy()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashmapTestHashSetTest {
    pub base: Test,
}

impl HashmapTestHashSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_set(Some(hash), 100);
        test_set(Some(collision_hash), 50);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashmapTestHashSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashmap-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrHashmapTestHashSetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashmapTestHashSetTest>>(TestFactoryImplVtable::<
                    HashmapTestHashSetTest,
                >::new_hashmap_test_hash_set_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashmapTestHashSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHMAP_TEST_HASH_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashmapTestHashSetTestVtable {
    pub destroy: unsafe fn(*mut HashmapTestHashSetTest),
    pub delete: unsafe fn(*mut HashmapTestHashSetTest),
    pub set_up: unsafe fn(*mut HashmapTestHashSetTest),
    pub tear_down: unsafe fn(*mut HashmapTestHashSetTest),
    pub test_body: unsafe fn(*mut HashmapTestHashSetTest),
    pub setup: unsafe fn(*mut HashmapTestHashSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHMAP_TEST_HASH_SET_TEST_VTABLE: rt::Const<(rt::VTable<HashmapTestHashSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashmapTestHashSetTestVtable {
            destroy: HashmapTestHashSetTest::destroy,
            delete: |p0| unsafe {
                HashmapTestHashSetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashmapTestHashSetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

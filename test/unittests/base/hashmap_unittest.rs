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

use std::ptr;
use crate::lib::memory::{UniquePtrHashmapTestHashSetTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::copies::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntSet {
    pub hash: Option<unsafe fn(u32) -> u32>,
    pub map: HashMap,
}

impl IntSet {
    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, hash: Option<unsafe fn(u32) -> u32>) {
        self.m().hash = hash;
        self.map.construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
    }

    #[inline]
    pub unsafe fn insert(&self, x: i32) {
        // 0 corresponds to (void*)nullptr - illegal key value
        let _cmp = 0 != x;
        rt::check!(_cmp, v8_fatal, c"0 != x");
        let p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.map,
            Ptr::to(&mut Ptr::new(x as usize as *mut rt::c_void)),
            rt::known(self.hash)(x as u32),
        );
        // insert is set!
        rt::check!(!p.is_null(), v8_fatal, c"(p) != nullptr");
        check_eq!(Ptr::new(x as usize as *mut rt::c_void), p.key, c"reinterpret_cast<void*>(x) == p->key");
        // we don't care about p->value
    }

    #[inline]
    pub unsafe fn remove(&self, x: i32) {
        // 0 corresponds to (void*)nullptr - illegal key value
        let _cmp = 0 != x;
        rt::check!(_cmp, v8_fatal, c"0 != x");
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &self.map,
            Ptr::to(&mut Ptr::new(x as usize as *mut rt::c_void)),
            rt::known(self.hash)(x as u32),
        );
    }

    #[inline]
    pub unsafe fn present(&self, x: i32) -> bool {
        let p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.map,
            Ptr::to(&mut Ptr::new(x as usize as *mut rt::c_void)),
            rt::known(self.hash)(x as u32),
        );
        if !p.is_null() {
            check_eq!(Ptr::new(x as usize as *mut rt::c_void), p.key, c"reinterpret_cast<void*>(x) == p->key");
        }
        !p.is_null()
    }

    #[inline]
    pub unsafe fn clear(&self) { TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::clear(&self.map); }

    #[inline]
    pub unsafe fn occupancy(&self) -> u32 {
        let mut count: u32 = 0;
        let mut p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::start(&self.map);
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::next(&self.map, p);
        }
        let _cmp = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::occupancy(&self.map) as f64
            == count as f64;
        rt::check!(_cmp, v8_fatal, c"map_.occupancy() == static_cast<double>(count)");
        count
    }
}

impl rt::Destroy for IntSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut IntSet) { IntSet::destroy(&*this) }
}

pub unsafe fn hash(key: u32) -> u32 { 23 }

pub unsafe fn collision_hash(key: u32) -> u32 { key & 3 }

pub unsafe fn test_set(hash: Option<unsafe fn(u32) -> u32>, size: i32) {
    rt::object!(set = IntSet::construct(hash));
    check_eq!(0, set.occupancy(), c"0u == set.occupancy()");
    set.insert(1);
    set.insert(2);
    set.insert(3);
    check_eq!(3, set.occupancy(), c"3u == set.occupancy()");
    set.insert(2);
    set.insert(3);
    check_eq!(3, set.occupancy(), c"3u == set.occupancy()");
    check!(set.present(1), c"set.Present(1)");
    check!(set.present(2), c"set.Present(2)");
    check!(set.present(3), c"set.Present(3)");
    check!(!set.present(4), c"!set.Present(4)");
    check_eq!(3, set.occupancy(), c"3u == set.occupancy()");
    set.remove(1);
    check!(!set.present(1), c"!set.Present(1)");
    check!(set.present(2), c"set.Present(2)");
    check!(set.present(3), c"set.Present(3)");
    check_eq!(2, set.occupancy(), c"2u == set.occupancy()");
    set.remove(3);
    check!(!set.present(1), c"!set.Present(1)");
    check!(set.present(2), c"set.Present(2)");
    check!(!set.present(3), c"!set.Present(3)");
    check_eq!(1, set.occupancy(), c"1u == set.occupancy()");
    set.clear();
    check_eq!(0, set.occupancy(), c"0u == set.occupancy()");
    // Insert a long series of values.
    let start: i32 = 453;
    let factor: i32 = 13;
    let offset: i32 = 7;
    let n = size as u32;
    let mut x = start;
    for i in 0..n {
        let _cmp = i as f64 == set.occupancy() as f64;
        rt::check!(_cmp, v8_fatal, c"i == static_cast<double>(set.occupancy())");
        set.insert(x);
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
    }
    let _cmp = n as f64 == set.occupancy() as f64;
    rt::check!(_cmp, v8_fatal, c"n == static_cast<double>(set.occupancy())");
    // Verify the same sequence of values.
    x = start;
    for _ in 0..n {
        check!(set.present(x), c"set.Present(x)");
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
    }
    let _cmp = n as f64 == set.occupancy() as f64;
    rt::check!(_cmp, v8_fatal, c"n == static_cast<double>(set.occupancy())");
    // Remove all these values.
    x = start;
    for i in 0..n {
        let _cmp = n.wrapping_sub(i) as f64 == set.occupancy() as f64;
        rt::check!(_cmp, v8_fatal, c"n - i == static_cast<double>(set.occupancy())");
        check!(set.present(x), c"set.Present(x)");
        set.remove(x);
        check!(!set.present(x), c"!set.Present(x)");
        x = add_with_wraparound(mul_with_wraparound_i32(x, factor), offset);
        // Verify the expected values are still there.
        let mut y = start;
        for j in 0..n {
            if j <= i {
                check!(!set.present(y), c"!set.Present(y)");
            } else {
                check!(set.present(y), c"set.Present(y)");
            }
            y = add_with_wraparound(mul_with_wraparound_i32(y, factor), offset);
        }
    }
    check_eq!(0, set.occupancy(), c"0u == set.occupancy()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashmapTestHashSetTest {
    pub base: Test,
}

rt::derives!(HashmapTestHashSetTest, base: Test);

impl HashmapTestHashSetTest {
    pub unsafe fn test_body(&self) {
        test_set(Some(hash), 100);
        test_set(Some(collision_hash), 50);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashSet".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    168,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashmap-unittest.cc".p(),
                168,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashmap-unittest.cc".p(),
                168,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashmapTestHashSetTest>(TestFactoryImpl::<
                    HashmapTestHashSetTest,
                >::new_hashmap_test_hash_set_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashmapTestHashSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHMAP_TEST_HASH_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: HashmapTestHashSetTestVtable {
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

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/slot-set-unittest.cc

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapU32U32, ne};
use crate::lib::memory::{
    UniquePtrPossiblyEmptyBucketsContainsAndInsertTest, UniquePtrPossiblyEmptyBucketsTestWordsForBucketsTest,
    UniquePtrSlotSetBucketsForSizeTest, UniquePtrSlotSetKeepsBucketsThatHadSlotsTest,
    UniquePtrTypedSlotSetClearInvalidSlotsTest, UniquePtrTypedSlotSetIterateTest, UniquePtrTypedSlotSetMergeTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tree::TreeNodeU32U32;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_eq, check_eq_3, v8_fatal};
use crate::src::common::globals::BITS_PER_BYTE;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, SlotCallbackResult};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{IterationMode, PossiblyEmptyBuckets, SlotSet, SlotType, TypedSlotSet, TypedSlots};
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3, expect_false, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTestWordsForBucketsTest {
    pub base: Test,
}

rt::derives!(PossiblyEmptyBucketsTestWordsForBucketsTest, base: Test);

impl PossiblyEmptyBucketsTestWordsForBucketsTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets(PossiblyEmptyBuckets::BITS_PER_WORD as usize)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets(PossiblyEmptyBuckets::kBitsPerWord)",
            c"1U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            21
        );
        expect_eq!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets((PossiblyEmptyBuckets::BITS_PER_WORD - 1) as usize)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord - 1)",
            c"1U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            24
        );
        expect_eq!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets((PossiblyEmptyBuckets::BITS_PER_WORD + 1) as usize)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord + 1)",
            c"2U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            27
        );
        expect_eq!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets(
                (5 * PossiblyEmptyBuckets::BITS_PER_WORD - 1) as usize
            )),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord - 1)",
            c"5U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            31
        );
        expect_eq!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets((5 * PossiblyEmptyBuckets::BITS_PER_WORD) as usize)),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord)",
            c"5U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            34
        );
        expect_eq_2!(
            Ptr::to(&mut PossiblyEmptyBuckets::words_for_buckets(
                (5 * PossiblyEmptyBuckets::BITS_PER_WORD + 1) as usize
            )),
            Ptr::to(&mut 6),
            usize,
            u32,
            c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord + 1)",
            c"6U",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            37
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PossiblyEmptyBucketsTest".p(), rt::zeroed!(allocator<i8>))).0), c"WordsForBuckets".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/slot-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 18)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 18), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 18), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPossiblyEmptyBucketsTestWordsForBucketsTest>(TestFactoryImpl::<PossiblyEmptyBucketsTestWordsForBucketsTest>::new_possibly_empty_buckets_test_words_for_buckets_test())).0).release().cast())
    };
}

impl PossiblyEmptyBucketsTestWordsForBucketsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(POSSIBLY_EMPTY_BUCKETS_TEST_WORDS_FOR_BUCKETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTestWordsForBucketsTestVtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub delete: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub set_up: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub tear_down: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub test_body: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub setup: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POSSIBLY_EMPTY_BUCKETS_TEST_WORDS_FOR_BUCKETS_TEST_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBucketsTestWordsForBucketsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PossiblyEmptyBucketsTestWordsForBucketsTestVtable {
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
pub struct SlotSetBucketsForSizeTest {
    pub base: Test,
}

rt::derives!(SlotSetBucketsForSizeTest, base: Test);

impl SlotSetBucketsForSizeTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut (SlotSet::BUCKETS_REGULAR_PAGE as usize)),
            Ptr::to(&mut BasicSlotSet::<4>::buckets_for_size(NormalPage::PAGE_SIZE as usize)),
            usize,
            usize,
            c"static_cast<size_t>(SlotSet::kBucketsRegularPage)",
            c"SlotSet::BucketsForSize(NormalPage::kPageSize)",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            42
        );
        expect_eq_2!(
            Ptr::to(&mut (SlotSet::BUCKETS_REGULAR_PAGE as usize * 2)),
            Ptr::to(&mut BasicSlotSet::<4>::buckets_for_size((NormalPage::PAGE_SIZE * 2) as usize)),
            usize,
            usize,
            c"static_cast<size_t>(SlotSet::kBucketsRegularPage) * 2",
            c"SlotSet::BucketsForSize(NormalPage::kPageSize * 2)",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            45
        );
    }
}

pub static SLOT_SET_BUCKETS_FOR_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_slot_set_buckets_for_size_test_test_info() {
    *SLOT_SET_BUCKETS_FOR_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"BucketsForSize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    40,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                40,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                40,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSlotSetBucketsForSizeTest>(
                    TestFactoryImpl::<SlotSetBucketsForSizeTest>::new_slot_set_buckets_for_size_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SlotSetBucketsForSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SLOT_SET_BUCKETS_FOR_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetBucketsForSizeTestVtable {
    pub destroy: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub delete: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub set_up: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub tear_down: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub test_body: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub setup: unsafe fn(*mut SlotSetBucketsForSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOT_SET_BUCKETS_FOR_SIZE_TEST_VTABLE: rt::Const<(rt::VTable<SlotSetBucketsForSizeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SlotSetBucketsForSizeTestVtable {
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
pub struct PossiblyEmptyBucketsContainsAndInsertTest {
    pub base: Test,
}

rt::derives!(PossiblyEmptyBucketsContainsAndInsertTest, base: Test);

impl PossiblyEmptyBucketsContainsAndInsertTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(PossiblyEmptyBuckets, possibly_empty_buckets = PossiblyEmptyBuckets::new());
        possibly_empty_buckets.insert(0, TEST_BODY_BUCKETS as usize);
        let last = (size_of::<usize>() as i32).wrapping_mul(BITS_PER_BYTE).wrapping_sub(2);
        possibly_empty_buckets.insert(last as usize, TEST_BODY_BUCKETS as usize);
        expect_true!(
            possibly_empty_buckets.contains(0),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(0)",
            54
        );
        expect_true!(
            possibly_empty_buckets.contains(last as usize),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(last)",
            55
        );
        possibly_empty_buckets.insert((last + 1) as usize, TEST_BODY_BUCKETS as usize);
        expect_true!(
            possibly_empty_buckets.contains(0),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(0)",
            57
        );
        expect_true!(
            possibly_empty_buckets.contains(last as usize),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(last)",
            58
        );
        expect_true_2!(
            possibly_empty_buckets.contains((last + 1) as usize),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(last + 1)",
            59
        );
    }
}

pub static POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_possibly_empty_buckets_contains_and_insert_test_test_info() {
    *POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PossiblyEmptyBuckets".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsAndInsert".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/slot-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 48), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPossiblyEmptyBucketsContainsAndInsertTest>(TestFactoryImpl::<PossiblyEmptyBucketsContainsAndInsertTest>::new_possibly_empty_buckets_contains_and_insert_test())).0).release().cast())
    };
}

pub const TEST_BODY_BUCKETS: i32 = 100;

impl PossiblyEmptyBucketsContainsAndInsertTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsContainsAndInsertTestVtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub delete: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub set_up: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub tear_down: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub test_body: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub setup: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBucketsContainsAndInsertTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PossiblyEmptyBucketsContainsAndInsertTestVtable {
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
pub struct SlotSetKeepsBucketsThatHadSlotsTest {
    pub base: Test,
}

rt::derives!(SlotSetKeepsBucketsThatHadSlotsTest, base: Test);

impl SlotSetKeepsBucketsThatHadSlotsTest {
    pub unsafe fn test_body(&self) {
        let buckets = SlotSet::BUCKETS_REGULAR_PAGE as usize;
        let emptied_bucket: usize = 1;
        let used_bucket: usize = 2;
        let set = SlotSet::allocate(buckets);
        set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            BasicSlotSet::<4>::offset_for_bucket(emptied_bucket),
        );
        set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            BasicSlotSet::<4>::offset_for_bucket(used_bucket),
        );
        let mut visited: usize = 0;
        let keep_used = {
            let visited = visited.p();
            move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                *visited.m() = (*visited).wrapping_add(1);
                if BasicSlotSet::<4>::bucket_for_slot(slot.address()) == used_bucket {
                    SlotCallbackResult::KEEP_SLOT
                } else {
                    SlotCallbackResult::REMOVE_SLOT
                }
            }
        };
        rt::scoped!(PossiblyEmptyBuckets, possibly_empty_buckets = PossiblyEmptyBuckets::new());
        // Loses its only slot now, so the mutator may need the bucket again.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut set.iterate_and_track_empty_buckets(
                NULL_ADDRESS,
                0,
                buckets,
                keep_used,
                possibly_empty_buckets.p()
            )),
            u32,
            usize,
            c"1u",
            c"set->IterateAndTrackEmptyBuckets( kNullAddress, 0, kBuckets, keep_used, &possibly_empty_buckets)",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            81
        );
        expect_eq!(
            Ptr::to(&mut 2),
            visited.p(),
            u32,
            usize,
            c"2u",
            c"visited",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            82
        );
        expect_true!(
            possibly_empty_buckets.is_empty(),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.IsEmpty()",
            83
        );
        // Got no slots in the meantime.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut set.iterate_and_track_empty_buckets(
                NULL_ADDRESS,
                0,
                buckets,
                keep_used,
                possibly_empty_buckets.p()
            )),
            u32,
            usize,
            c"1u",
            c"set->IterateAndTrackEmptyBuckets( kNullAddress, 0, kBuckets, keep_used, &possibly_empty_buckets)",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            88
        );
        expect_eq!(
            Ptr::to(&mut 3),
            visited.p(),
            u32,
            usize,
            c"3u",
            c"visited",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            89
        );
        expect_true!(
            possibly_empty_buckets.contains(emptied_bucket),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(kEmptiedBucket)",
            90
        );
        expect_false!(
            possibly_empty_buckets.contains(used_bucket),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.Contains(kUsedBucket)",
            91
        );
        expect_false!(
            set.check_possibly_empty_buckets(buckets, possibly_empty_buckets.p()),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"set->CheckPossiblyEmptyBuckets(kBuckets, &possibly_empty_buckets)",
            93
        );
        expect_true!(
            possibly_empty_buckets.is_empty(),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"possibly_empty_buckets.IsEmpty()",
            94
        );
        // The same for the other bucket. Then the whole set is empty.
        let remove_all = |_: CompressedMaybeObjectSlot| SlotCallbackResult::REMOVE_SLOT;
        {
            let mut t = rt::room!([bool; 2]);
            *t.p().cast::<bool>().m() = false;
            *t.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t.p().raw());
            for empty in rt::values(range.begin(), range.end()) {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut set.iterate_and_track_empty_buckets(NULL_ADDRESS, 0, buckets, remove_all, possibly_empty_buckets.p())), u32, usize, c"0u", c"set->IterateAndTrackEmptyBuckets( kNullAddress, 0, kBuckets, remove_all, &possibly_empty_buckets)", c"../../test/unittests/heap/slot-set-unittest.cc", 101);
                expect_eq_2!(
                    empty.p(),
                    Ptr::to(&mut possibly_empty_buckets.contains(used_bucket)),
                    bool,
                    bool,
                    c"empty",
                    c"possibly_empty_buckets.Contains(kUsedBucket)",
                    c"../../test/unittests/heap/slot-set-unittest.cc",
                    102
                );
            }
        }
        expect_true!(
            set.check_possibly_empty_buckets(buckets, possibly_empty_buckets.p()),
            c"../../test/unittests/heap/slot-set-unittest.cc",
            c"set->CheckPossiblyEmptyBuckets(kBuckets, &possibly_empty_buckets)",
            105
        );
        BasicSlotSet::<4>::delete(set.cast());
    }
}

pub static SLOT_SET_KEEPS_BUCKETS_THAT_HAD_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_slot_set_keeps_buckets_that_had_slots_test_test_info() {
    *SLOT_SET_KEEPS_BUCKETS_THAT_HAD_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SlotSet".p(), rt::zeroed!(allocator<i8>))).0), c"KeepsBucketsThatHadSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/slot-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 62), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/slot-set-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSlotSetKeepsBucketsThatHadSlotsTest>(TestFactoryImpl::<SlotSetKeepsBucketsThatHadSlotsTest>::new_slot_set_keeps_buckets_that_had_slots_test())).0).release().cast())
    };
}

impl SlotSetKeepsBucketsThatHadSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SLOT_SET_KEEPS_BUCKETS_THAT_HAD_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetKeepsBucketsThatHadSlotsTestVtable {
    pub destroy: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest),
    pub delete: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest),
    pub set_up: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest),
    pub tear_down: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest),
    pub test_body: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest),
    pub setup: unsafe fn(*mut SlotSetKeepsBucketsThatHadSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOT_SET_KEEPS_BUCKETS_THAT_HAD_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SlotSetKeepsBucketsThatHadSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SlotSetKeepsBucketsThatHadSlotsTestVtable {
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
pub struct TypedSlotSetIterateTest {
    pub base: Test,
}

rt::derives!(TypedSlotSetIterateTest, base: Test);

impl TypedSlotSetIterateTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TypedSlotSet, set = TypedSlotSet::new(0));
        // These two constants must be static as a workaround
        // for a MSVC++ bug about lambda captures, see the discussion at
        // https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
        let mut added: i32 = 0;
        let mut i: u32 = 0;
        while i < TypedSlots::MAX_OFFSET as u32 {
            let type_ = SlotType::from_raw((i % SlotType::Cleared as u32) as u8);
            set.insert(type_, i);
            added = added.wrapping_add(1);
            i += TEST_BODY_DELTA as u32;
        }
        let mut iterated: i32 = 0;
        set.iterate(
            {
                let iterated = iterated.p();
                move |type_: SlotType, addr: usize| -> SlotCallbackResult {
                    let mut i = addr as u32;
                    expect_eq_3!(
                        Ptr::to(&mut (i % SlotType::Cleared as u32)),
                        Ptr::to(&mut (type_ as u32)),
                        c"i % static_cast<uint8_t>(SlotType::kCleared)",
                        c"static_cast<uint32_t>(type)",
                        c"../../test/unittests/heap/slot-set-unittest.cc",
                        127
                    );
                    expect_eq_3!(
                        Ptr::to(&mut 0),
                        Ptr::to(&mut (i % TEST_BODY_DELTA as u32)),
                        c"0u",
                        c"i % kDelta",
                        c"../../test/unittests/heap/slot-set-unittest.cc",
                        128
                    );
                    *iterated.m() = (*iterated).wrapping_add(1);
                    if i % 2 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
                }
            },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        expect_eq!(
            added.p(),
            iterated.p(),
            i32,
            i32,
            c"added",
            c"iterated",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            133
        );
        iterated = 0;
        set.iterate(
            {
                let iterated = iterated.p();
                move |type_: SlotType, addr: usize| -> SlotCallbackResult {
                    let mut i = addr as u32;
                    expect_eq_3!(
                        Ptr::to(&mut 0),
                        Ptr::to(&mut (i % 2)),
                        c"0u",
                        c"i % 2",
                        c"../../test/unittests/heap/slot-set-unittest.cc",
                        138
                    );
                    *iterated.m() = (*iterated).wrapping_add(1);
                    SlotCallbackResult::KEEP_SLOT
                }
            },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        expect_eq_2!(
            Ptr::to(&mut (added / 2)),
            iterated.p(),
            i32,
            i32,
            c"added / 2",
            c"iterated",
            c"../../test/unittests/heap/slot-set-unittest.cc",
            143
        );
    }
}

pub static TYPED_SLOT_SET_ITERATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_iterate_test_test_info() {
    *TYPED_SLOT_SET_ITERATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypedSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"Iterate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypedSlotSetIterateTest>(TestFactoryImpl::<
                    TypedSlotSetIterateTest,
                >::new_typed_slot_set_iterate_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// These two constants must be static as a workaround
/// for a MSVC++ bug about lambda captures, see the discussion at
/// https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
pub const TEST_BODY_DELTA: i32 = 10000001;

impl TypedSlotSetIterateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_SLOT_SET_ITERATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetIterateTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetIterateTest),
    pub delete: unsafe fn(*mut TypedSlotSetIterateTest),
    pub set_up: unsafe fn(*mut TypedSlotSetIterateTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetIterateTest),
    pub test_body: unsafe fn(*mut TypedSlotSetIterateTest),
    pub setup: unsafe fn(*mut TypedSlotSetIterateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(rt::VTable<TypedSlotSetIterateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedSlotSetIterateTestVtable {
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
pub struct TypedSlotSetClearInvalidSlotsTest {
    pub base: Test,
}

rt::derives!(TypedSlotSetClearInvalidSlotsTest, base: Test);

impl TypedSlotSetClearInvalidSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TypedSlotSet, set = TypedSlotSet::new(0));
        let host_delta: i32 = 100;
        let entries: u32 = 10;
        for i in 0..entries {
            let type_ = SlotType::from_raw((i % SlotType::Cleared as u32) as u8);
            set.insert(type_, i * host_delta as u32);
        }
        rt::object!(invalid_ranges = MapU32U32::construct());
        let mut i: u32 = 1;
        while i < entries {
            invalid_ranges.insert_pair_pair::<TreeNodeU32U32, ()>(Ptr::to(&mut pair::with_u1(
                i * host_delta as u32,
                i * host_delta as u32 + 1,
            )));
            i += 2;
        }
        set.clear_invalid_slots(invalid_ranges);
        let it = invalid_ranges.begin_mut_2();
        while ne(it, invalid_ranges.end_mut_3()) {
            let start = it.arrow().first;
            let end = it.arrow().second;
            set.iterate(
                move |slot_type: SlotType, slot_addr: usize| -> SlotCallbackResult {
                    check!(
                        slot_addr < start as usize || slot_addr >= end as usize,
                        c"slot_addr < start || slot_addr >= end"
                    );
                    SlotCallbackResult::KEEP_SLOT
                },
                IterationMode::KEEP_EMPTY_CHUNKS,
            );
            it.inc();
        }
    }
}

pub static TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_clear_invalid_slots_test_test_info() {
    *TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypedSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearInvalidSlots".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    146,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                146,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                146,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypedSlotSetClearInvalidSlotsTest>(
                    TestFactoryImpl::<TypedSlotSetClearInvalidSlotsTest>::new_typed_slot_set_clear_invalid_slots_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypedSlotSetClearInvalidSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetClearInvalidSlotsTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub delete: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub set_up: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub test_body: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub setup: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedSlotSetClearInvalidSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedSlotSetClearInvalidSlotsTestVtable {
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
pub struct TypedSlotSetMergeTest {
    pub base: Test,
}

rt::derives!(TypedSlotSetMergeTest, base: Test);

impl TypedSlotSetMergeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TypedSlotSet, set0 = TypedSlotSet::new(0));
        rt::scoped!(TypedSlotSet, set1 = TypedSlotSet::new(0));
        for i in 0..TEST_BODY_ENTRIES {
            set0.insert(SlotType::EmbeddedObjectFull, 2 * i);
            set1.insert(SlotType::EmbeddedObjectFull, 2 * i + 1);
        }
        let mut count: u32 = 0;
        set0.merge(set1.p().cast());
        set0.iterate(
            {
                let count = count.p();
                move |slot_type: SlotType, slot_addr: usize| -> SlotCallbackResult {
                    if *count < TEST_BODY_ENTRIES {
                        check_eq_3!(slot_addr % 2, 0, c"slot_addr % 2 == 0");
                    } else {
                        check_eq_3!(slot_addr % 2, 1, c"slot_addr % 2 == 1");
                    }
                    *count.m() = (*count).wrapping_add(1);
                    SlotCallbackResult::KEEP_SLOT
                }
            },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        check_eq!(2 * TEST_BODY_ENTRIES, count, c"2 * kEntries == count");
        set1.iterate(
            |slot_type: SlotType, slot_addr: usize| -> SlotCallbackResult {
                // Unreachable.
                rt::check!(false, v8_fatal, c"false");
                SlotCallbackResult::KEEP_SLOT
            },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
    }
}

pub static TYPED_SLOT_SET_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_merge_test_test_info() {
    *TYPED_SLOT_SET_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypedSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"Merge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    176,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                176,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".p(),
                176,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypedSlotSetMergeTest>(TestFactoryImpl::<
                    TypedSlotSetMergeTest,
                >::new_typed_slot_set_merge_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_ENTRIES: u32 = 10000;

impl TypedSlotSetMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_SLOT_SET_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetMergeTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetMergeTest),
    pub delete: unsafe fn(*mut TypedSlotSetMergeTest),
    pub set_up: unsafe fn(*mut TypedSlotSetMergeTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetMergeTest),
    pub test_body: unsafe fn(*mut TypedSlotSetMergeTest),
    pub setup: unsafe fn(*mut TypedSlotSetMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_MERGE_TEST_VTABLE: rt::Const<(rt::VTable<TypedSlotSetMergeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedSlotSetMergeTestVtable {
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

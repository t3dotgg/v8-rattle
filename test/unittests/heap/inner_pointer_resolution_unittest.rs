// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/inner-pointer-resolution-unittest.cc

use crate::include::v8_data;
use crate::include::v8_internal::{MB, NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapMutablePage, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrInnerPointerResolutionHeapTestLargePageAfterEndTest,
    UniquePtrInnerPointerResolutionHeapTestUnusedLargeYoungPageTest,
    UniquePtrInnerPointerResolutionHeapTestUnusedRegularYoungPagesTest,
    UniquePtrInnerPointerResolutionTestAllMarkedTest, UniquePtrInnerPointerResolutionTestEmptyPageTest,
    UniquePtrInnerPointerResolutionTestFreePagesTest,
    UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartTest,
    UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestMarkedAreaOfManyCellsTest,
    UniquePtrInnerPointerResolutionTestMarkedAreaOfOneCellTest, UniquePtrInnerPointerResolutionTestMarkedAreasTest,
    UniquePtrInnerPointerResolutionTestNothingMarkedTest, UniquePtrInnerPointerResolutionTestOneLargePageTest,
    UniquePtrInnerPointerResolutionTestPagesOfBothKindTest, UniquePtrInnerPointerResolutionTestSeveralLargePagesTest,
    UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartTest,
    UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest,
    UniquePtrInnerPointerResolutionTestSomeMarkedTest,
    UniquePtrInnerPointerResolutionTestThreeMarkedAreasInSameCellTest,
    UniquePtrInnerPointerResolutionTestThreeMarkedObjectsInSameCellTest,
    UniquePtrInnerPointerResolutionTestTwoPagesTest,
    UniquePtrInnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorMutablePage, TreeNodeMutablePage};
use crate::lib::vector::{VectorI32Allocator, VectorObjectRequest};
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::api::api::Utils;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::logging::check_eq_3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AccessMode, AllocationHint, AllocationSpace, AllocationType, Executability, GarbageCollectionReason,
    GarbageCollector, PtrComprCageBase, TAGGED_SIZE, ZAP_VALUE,
};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::{ConservativeStackVisitor, ConservativeStackVisitorBase};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::heap::spaces::Space;
use crate::src::objects::casting::{cast, sbx_cast_ptr};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::RootVisitor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_inner_pointer_resolution_heap_test, get_type_id_inner_pointer_resolution_test,
};
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, WithCppHeapVtable,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    CountersMode, Isolate, WithContextMixinVtable, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
    cmp_helper_ne_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverInnerPointerResolutionHeapTest, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub const FULL_CELL: i32 = (MarkingBitmap::BITS_PER_CELL as i32).wrapping_mul(TAGGED_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixin<TMixin> {
    pub base: TMixin,
}

impl
    WithInnerPointerResolutionMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_INNER_POINTER_RESOLUTION_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

pub type WithInnerPointerResolutionMixinTestWithIsolate = WithInnerPointerResolutionMixin<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl WithInnerPointerResolutionMixinTestWithIsolate {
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
            &raw const WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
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

impl<TMixin: Copy> WithInnerPointerResolutionMixin<TMixin> {
    #[inline]
    pub unsafe fn resolve_inner_pointer<T: Copy>(this: *mut Self, maybe_inner_ptr: usize) -> usize
    where
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>:
            Isolate,
    {
        // This can only resolve inner pointers in the regular cage.
        let cage_base = PtrComprCageBase::from_isolate(<WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
        > as Isolate>::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
            >,
        ));
        ConservativeStackVisitorBase::<ConservativeStackVisitor>::find_base_ptr(
            &rt::scoped(ConservativeStackVisitor::new(
                <WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                > as Isolate>::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
                    >,
                ),
                std::ptr::null_mut::<RootVisitor>(),
            ))
            .0
            .base,
            maybe_inner_ptr,
            cage_base,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixin_2<TMixin> {
    pub destroy: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub delete: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub setup: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_INNER_POINTER_RESOLUTION_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInnerPointerResolutionMixin_2<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInnerPointerResolutionMixin_2::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>> { destroy: WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy, delete: |p0| unsafe {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithInnerPointerResolutionMixinVtable = WithInnerPointerResolutionMixin_2<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithInnerPointerResolutionMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInnerPointerResolutionMixinVtable {
        destroy: WithInnerPointerResolutionMixinTestWithIsolate::destroy,
        delete: |p0| unsafe {
            WithInnerPointerResolutionMixinTestWithIsolate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest {
    pub base: WithInnerPointerResolutionMixinTestWithIsolate,
    pub pages: MapMutablePage,
    pub next_page_id: i32,
    pub objects: VectorObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRequest {
    /// The only required field.
    pub size: i32,
    pub type_: InnerPointerResolutionTestObjectRequestEnum,
    pub marked: InnerPointerResolutionTestObjectRequestEnum_2,
    /// If index_in_cell >= 0, the object is placed at the lowest address s.t.
    /// MarkingBitmap::index_in_cell(MarkingBitmap::address_to_index(address)) ==
    /// index_in_cell. To achieve this, padding (i.e., introducing a free-space
    /// object of the appropriate size) may be necessary. If padding ==
    /// CONSECUTIVE, no such padding is allowed and it is just checked that
    /// object layout is as intended.
    pub index_in_cell: i32,
    pub padding: InnerPointerResolutionTestObjectRequestEnum_3,
    /// The id of the page on which the object was allocated and its address are
    /// stored here.
    pub page_id: i32,
    pub address: usize,
}

pub type InnerPointerResolutionTestObjectRequestEnum = u32;
impl ObjectRequest {
    pub const REGULAR: InnerPointerResolutionTestObjectRequestEnum = 0;
    pub const FREE: InnerPointerResolutionTestObjectRequestEnum = 1;
    pub const LARGE: InnerPointerResolutionTestObjectRequestEnum = 2;
}

pub type InnerPointerResolutionTestObjectRequestEnum_2 = u32;
impl ObjectRequest {
    pub const UNMARKED: InnerPointerResolutionTestObjectRequestEnum_2 = 0;
    pub const MARKED: InnerPointerResolutionTestObjectRequestEnum_2 = 1;
    pub const MARKED_AREA: InnerPointerResolutionTestObjectRequestEnum_2 = 2;
}

pub type InnerPointerResolutionTestObjectRequestEnum_3 = u32;
impl ObjectRequest {
    pub const CONSECUTIVE: InnerPointerResolutionTestObjectRequestEnum_3 = 0;
    pub const PAD_UNMARKED: InnerPointerResolutionTestObjectRequestEnum_3 = 1;
    pub const PAD_MARKED: InnerPointerResolutionTestObjectRequestEnum_3 = 2;
}

impl InnerPointerResolutionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInnerPointerResolutionMixinTestWithIsolate::construct(
            this as *mut WithInnerPointerResolutionMixinTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        MapMutablePage::construct(&raw mut (*this).pages);
        (*this).next_page_id = 0;
        (*this).objects = VectorObjectRequest::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        let mut begin = MapMutablePage::begin(&raw mut (*this).pages);
        let end = MapMutablePage::end(&raw mut (*this).pages);
        while ne::<i32, *mut MutablePage, TreeNodeMutablePage>(begin, end) {
            let page = (*__map_iterator::<TreeIteratorMutablePage>::deref(&raw const begin)).second;
            MemoryAllocator::free(Self::allocator(this), MemoryAllocatorFreeMode::Immediately, page);
            __map_iterator::<TreeIteratorMutablePage>::inc(&raw mut begin);
        }
        VectorObjectRequest::destroy(&raw mut (*this).objects);
        MapMutablePage::destroy_4::<allocator<TreeNodeMutablePage>>(&raw mut (*this).pages);
        WithInnerPointerResolutionMixinTestWithIsolate::destroy(
            this as *mut WithInnerPointerResolutionMixinTestWithIsolate,
        );
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        isolate::Isolate::heap(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ))
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut MemoryAllocator { Heap::memory_allocator(Self::heap(this)) }

    // Create, free and lookup pages, normal or large.

    #[inline]
    pub unsafe fn create_normal_page(this: *mut Self) -> i32 {
        let old_space = Heap::old_space(Self::heap(this));
        let page = MemoryAllocator::allocate_page(
            Self::allocator(this),
            AllocationMode::Regular,
            old_space as *mut Space,
            Executability::NOT_EXECUTABLE,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<NormalPage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let page_id = (*this).next_page_id;
        (*this).next_page_id = page_id.wrapping_add(1);
        *MapMutablePage::index_4(&raw mut (*this).pages, &raw const page_id) = page as *mut MutablePage;
        page_id
    }

    #[inline]
    pub unsafe fn create_large_page(this: *mut Self, size: usize) -> i32 {
        let lo_space = Heap::lo_space(Self::heap(this));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<OldLargeObjectSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"lo_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const lo_space,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let page = MemoryAllocator::allocate_large_page(
            Self::allocator(this),
            lo_space as *mut LargeObjectSpace,
            size,
            Executability::NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LargePage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let page_id = (*this).next_page_id;
        (*this).next_page_id = page_id.wrapping_add(1);
        *MapMutablePage::index_4(&raw mut (*this).pages, &raw const page_id) = page as *mut MutablePage;
        page_id
    }

    #[inline]
    pub unsafe fn free_page(this: *mut Self, page_id: i32) {
        let it = MapMutablePage::find(&raw mut (*this).pages, &raw const page_id);
        MemoryAllocator::free(
            Self::allocator(this),
            MemoryAllocatorFreeMode::Immediately,
            (*__map_iterator::<TreeIteratorMutablePage>::arrow(&raw const it)).second,
        );
        MapMutablePage::erase_tree_iterator::<TreeNodeMutablePage>(&raw mut (*this).pages, it);
    }

    #[inline]
    pub unsafe fn lookup_page(this: *mut Self, page_id: i32) -> *mut MutablePage {
        let it = MapMutablePage::find(&raw mut (*this).pages, &raw const page_id);
        (*__map_iterator::<TreeIteratorMutablePage>::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn is_page_alive(this: *mut Self, page_id: i32) -> bool {
        ne::<i32, *mut MutablePage, TreeNodeMutablePage>(
            MapMutablePage::find(&raw mut (*this).pages, &raw const page_id),
            MapMutablePage::end(&raw mut (*this).pages),
        )
    }

    /// Creates a list of objects in a page and ensures that the page is iterable.
    #[inline]
    pub unsafe fn create_objects_in_page(this: *mut Self, objects: *const VectorObjectRequest) -> i32 {
        let page_id = Self::create_normal_page(this);
        let page = Self::lookup_page(this, page_id);
        let mut ptr = BasePage::area_start(page as *const BasePage);
        for mut object in
            rt::values(VectorObjectRequest::begin_const(objects).__i, VectorObjectRequest::end_const(objects).__i)
        {
            // Check if padding is needed.
            let mut index_in_cell = MarkingBitmap::index_in_cell(MarkingBitmap::address_to_index(ptr)) as i32;
            if object.index_in_cell < 0 {
                object.index_in_cell = index_in_cell;
            } else if object.padding != ObjectRequest::CONSECUTIVE {
                let needed_padding_size = ((MarkingBitmap::BITS_PER_CELL
                    .wrapping_add(object.index_in_cell as u32)
                    .wrapping_sub(index_in_cell as u32)
                    % MarkingBitmap::BITS_PER_CELL) as i32)
                    .wrapping_mul(TAGGED_SIZE);
                if needed_padding_size > 0 {
                    let pad = ObjectRequest {
                        size: needed_padding_size,
                        type_: ObjectRequest::FREE,
                        marked: if object.padding == ObjectRequest::PAD_MARKED {
                            ObjectRequest::MARKED_AREA
                        } else {
                            ObjectRequest::UNMARKED
                        },
                        index_in_cell,
                        padding: ObjectRequest::CONSECUTIVE,
                        page_id,
                        address: ptr,
                    };
                    ptr = ptr.wrapping_add(needed_padding_size as usize);
                    Self::create_object(this, &raw const pad);
                    index_in_cell = MarkingBitmap::index_in_cell(MarkingBitmap::address_to_index(ptr)) as i32;
                }
            }
            // This will fail if the marking bitmap's implementation parameters change
            // (e.g., MarkingBitmap::BITS_PER_CELL) or the size of the page header
            // changes. In this case, the tests will need to be revised accordingly.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"index_in_cell".as_ptr(),
                    c"object.index_in_cell".as_ptr(),
                    &raw const index_in_cell,
                    &raw const object.index_in_cell,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            object.page_id = page_id;
            object.address = ptr;
            ptr = ptr.wrapping_add(object.size as usize);
            Self::create_object(this, &raw const object);
        }
        // Create one last object that uses the remaining space on the page; this
        // simulates freeing the page's LAB.
        let remaining_size = BasePage::area_end(page as *const BasePage).wrapping_sub(ptr) as i32;
        let index = MarkingBitmap::address_to_index(ptr);
        let mut index_in_cell = MarkingBitmap::index_in_cell(index);
        let last = ObjectRequest {
            size: remaining_size,
            type_: ObjectRequest::FREE,
            marked: ObjectRequest::UNMARKED,
            index_in_cell: index_in_cell as i32,
            padding: ObjectRequest::CONSECUTIVE,
            page_id,
            address: ptr,
        };
        Self::create_object(this, &raw const last);
        page_id
    }

    #[inline]
    pub unsafe fn create_large_objects(
        ret: *mut VectorI32Allocator,
        this: *mut Self,
        objects: *const VectorObjectRequest,
    ) {
        *ret = VectorI32Allocator::new();
        let _result = rt::guard(ret);
        for mut object in
            rt::values(VectorObjectRequest::begin_const(objects).__i, VectorObjectRequest::end_const(objects).__i)
        {
            let page_id = Self::create_large_page(this, object.size as usize);
            let page = Self::lookup_page(this, page_id);
            object.page_id = page_id;
            object.address = BasePage::area_start(page as *const BasePage);
            check_eq_3!(
                object.address.wrapping_add(object.size as usize),
                BasePage::area_end(page as *const BasePage),
                c"object.address + object.size == page->area_end()"
            );
            Self::create_object(this, &raw const object);
            VectorI32Allocator::push_back(ret, page_id);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn create_object(this: *mut Self, object: *const ObjectRequest) {
        VectorObjectRequest::push_back_5(&raw mut (*this).objects, object);
        // "Allocate" (i.e., manually place) the object in the page, set the map
        // and the size.
        match (*object).type_ {
            ObjectRequest::REGULAR | ObjectRequest::LARGE => {
                let roots = ReadOnlyRoots::from_heap(Self::heap(this));
                let heap_object = HeapObject::from_address((*object).address);
                HeapObject::set_map_after_allocation::<isolate::Isolate>(
                    heap_object.arrow(),
                    Heap::isolate(Self::heap(this)),
                    <Tagged<Map>>::from_tagged_read_only(roots.unchecked_fixed_array_map()),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                let arr = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object);
                FixedArrayBase::set_length(
                    arr.arrow() as *mut FixedArrayBase,
                    ((*object).size.wrapping_sub(<TaggedArrayBase<FixedArray, Object>>::size_for(0)) / TAGGED_SIZE)
                        as u32,
                );
            }
            ObjectRequest::FREE => {
                Heap::create_filler_object_at(
                    Self::heap(this),
                    (*object).address,
                    (*object).size,
                    StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                    optional::<AllocationType>::new_allocation_type(),
                );
            }
            _ => {}
        }
        // Mark the object in the bitmap, if necessary.
        match (*object).marked {
            ObjectRequest::UNMARKED => {}
            ObjectRequest::MARKED => {
                MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark(
                    Heap::marking_state(Self::heap(this))
                        as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
                    HeapObject::from_address((*object).address),
                );
            }
            ObjectRequest::MARKED_AREA => {
                let page = Self::lookup_page(this, (*object).page_id);
                MarkingBitmap::set_range::<{ AccessMode::NON_ATOMIC as i32 }>(
                    MutablePage::marking_bitmap(page),
                    MarkingBitmap::address_to_index((*object).address),
                    MarkingBitmap::limit_address_to_index((*object).address.wrapping_add((*object).size as usize)),
                );
            }
            _ => {}
        }
    }

    /// This must be called with a created object and an offset inside it.
    #[inline]
    pub unsafe fn run_test_inside(this: *mut Self, object: *const ObjectRequest, offset: i32) {
        let base_ptr = WithInnerPointerResolutionMixinTestWithIsolate::resolve_inner_pointer::<
            WithDefaultPlatformMixinVtable<Test>,
        >(
            this as *mut WithInnerPointerResolutionMixinTestWithIsolate,
            (*object).address.wrapping_add(offset as usize),
        );
        let should_return_null =
            !Self::is_page_alive(this, (*object).page_id) || (*object).type_ == ObjectRequest::FREE;
        if should_return_null {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"base_ptr".as_ptr(),
                    NULL_ADDRESS_STATIC.p(),
                    &raw const base_ptr,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            247,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"object.address".as_ptr(),
                    c"base_ptr".as_ptr(),
                    &raw const (*object).address,
                    &raw const base_ptr,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            249,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    /// This must be called with an address not contained in any created object.
    #[inline]
    pub unsafe fn run_test_outside(this: *mut Self, ptr: usize) {
        let base_ptr = WithInnerPointerResolutionMixinTestWithIsolate::resolve_inner_pointer::<
            WithDefaultPlatformMixinVtable<Test>,
        >(this as *mut WithInnerPointerResolutionMixinTestWithIsolate, ptr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"base_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const base_ptr,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn test_all(this: *mut Self) {
        for object in rt::values(
            VectorObjectRequest::begin(&raw mut (*this).objects).__i,
            VectorObjectRequest::end(&raw mut (*this).objects).__i,
        ) {
            Self::run_test_inside(this, &raw const object, 0);
            Self::run_test_inside(this, &raw const object, 1);
            Self::run_test_inside(this, &raw const object, object.size / 2);
            Self::run_test_inside(this, &raw const object, object.size.wrapping_sub(1));
        }
        let mut begin = MapMutablePage::begin(&raw mut (*this).pages);
        let end = MapMutablePage::end(&raw mut (*this).pages);
        while ne::<i32, *mut MutablePage, TreeNodeMutablePage>(begin, end) {
            let page = (*__map_iterator::<TreeIteratorMutablePage>::deref(&raw const begin)).second;
            let outside_ptr = BasePage::area_start(page as *const BasePage).wrapping_sub(3);
            Self::run_test_outside(this, outside_ptr);
            __map_iterator::<TreeIteratorMutablePage>::inc(&raw mut begin);
        }
        Self::run_test_outside(this, NULL_ADDRESS);
        Self::run_test_outside(this, 42);
        if !Self::is_zap_page_allocated(this) {
            Self::run_test_outside(this, ZAP_VALUE);
        }
    }

    #[inline]
    pub unsafe fn is_zap_page_allocated(this: *const Self) -> bool {
        !MemoryAllocator::lookup_chunk_containing_address(Self::allocator(this), ZAP_VALUE).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_VTABLE: rt::Const<(rt::VTable<InnerPointerResolutionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InnerPointerResolutionTestVtable {
            destroy: InnerPointerResolutionTest::destroy,
            delete: |p0| unsafe {
                InnerPointerResolutionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestEmptyPageTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestEmptyPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        InnerPointerResolutionTest::create_objects_in_page(
            this as *mut InnerPointerResolutionTest,
            &rt::scoped(VectorObjectRequest::new()).0,
        );
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestEmptyPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrInnerPointerResolutionTestEmptyPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestEmptyPageTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestEmptyPageTest>::new_inner_pointer_resolution_test_empty_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestEmptyPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_EMPTY_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestEmptyPageTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestEmptyPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_EMPTY_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestEmptyPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestEmptyPageTestVtable {
        destroy: InnerPointerResolutionTestEmptyPageTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestEmptyPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestEmptyPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Tests with some objects laid out randomly.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestNothingMarkedTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestNothingMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 9]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 9,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_nothing_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestNothingMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NothingMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                298,
            ),
            UniquePtrInnerPointerResolutionTestNothingMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestNothingMarkedTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestNothingMarkedTest>::new_inner_pointer_resolution_test_nothing_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestNothingMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests with some objects laid out randomly.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestNothingMarkedTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestNothingMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestNothingMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestNothingMarkedTestVtable {
        destroy: InnerPointerResolutionTestNothingMarkedTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestNothingMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestNothingMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestAllMarkedTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestAllMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 9]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 9,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_all_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestAllMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                313,
            ),
            UniquePtrInnerPointerResolutionTestAllMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestAllMarkedTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestAllMarkedTest>::new_inner_pointer_resolution_test_all_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestAllMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestAllMarkedTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestAllMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestAllMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestAllMarkedTestVtable {
        destroy: InnerPointerResolutionTestAllMarkedTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestAllMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestAllMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSomeMarkedTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSomeMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 9]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 9,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_some_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSomeMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SomeMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                328,
            ),
            UniquePtrInnerPointerResolutionTestSomeMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestSomeMarkedTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestSomeMarkedTest>::new_inner_pointer_resolution_test_some_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSomeMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSomeMarkedTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestSomeMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSomeMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSomeMarkedTestVtable {
        destroy: InnerPointerResolutionTestSomeMarkedTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSomeMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSomeMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreasTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestMarkedAreasTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 9]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 9,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_areas_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestMarkedAreasTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkedAreas".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrInnerPointerResolutionTestMarkedAreasTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestMarkedAreasTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestMarkedAreasTest>::new_inner_pointer_resolution_test_marked_areas_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestMarkedAreasTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreasTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestMarkedAreasTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestMarkedAreasTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreasTestVtable {
        destroy: InnerPointerResolutionTestMarkedAreasTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestMarkedAreasTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestMarkedAreasTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Tests with specific object layout, to cover interesting and corner cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Some initial large unmarked object, followed by a small marked object
        // towards the end of the cell.
        // Then three marked objects in the same cell.
        // This marked object is in the next cell.
        {
            let mut t = rt::room!([ObjectRequest; 6]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 5 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: 20,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 8 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: 3,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: 11,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 5 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: 23,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: 17,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 6,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_three_marked_objects_in_same_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestThreeMarkedObjectsInSameCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreeMarkedObjectsInSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    360,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                360,
            ),
            UniquePtrInnerPointerResolutionTestThreeMarkedObjectsInSameCellTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest>,
                >(TestFactoryImplVtable::<
                    InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest,
                >::new_inner_pointer_resolution_test_three_marked_objects_in_same_cell_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests with specific object layout, to cover interesting and corner cases.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestThreeMarkedObjectsInSameCellTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestThreeMarkedObjectsInSameCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestThreeMarkedObjectsInSameCellTestVtable {
        destroy: InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Some initial large unmarked object, followed by a small marked area
        // towards the end of the cell.
        // Then three marked areas in the same cell.
        // This marked area is in the next cell.
        {
            let mut t = rt::room!([ObjectRequest; 6]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 5 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 20,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 8 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 3,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 11,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 5 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 23,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 17,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 6,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_three_marked_areas_in_same_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestThreeMarkedAreasInSameCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreeMarkedAreasInSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                379,
            ),
            UniquePtrInnerPointerResolutionTestThreeMarkedAreasInSameCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestThreeMarkedAreasInSameCellTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestThreeMarkedAreasInSameCellTest>::new_inner_pointer_resolution_test_three_marked_areas_in_same_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestThreeMarkedAreasInSameCellTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionTestThreeMarkedAreasInSameCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestThreeMarkedAreasInSameCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestThreeMarkedAreasInSameCellTestVtable {
        destroy: InnerPointerResolutionTestThreeMarkedAreasInSameCellTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestThreeMarkedAreasInSameCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestThreeMarkedAreasInSameCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 1]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [ObjectRequest {
                            size: 16 * TAGGED_SIZE,
                            type_: ObjectRequest::REGULAR,
                            marked: ObjectRequest::UNMARKED,
                            index_in_cell: 30,
                            padding: ObjectRequest::PAD_MARKED,
                            page_id: -1,
                            address: NULL_ADDRESS,
                        }];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 1,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_at_page_start_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallMarkedAreaAtPageStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest>::new_inner_pointer_resolution_test_small_marked_area_at_page_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSmallMarkedAreaAtPageStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaAtPageStartTestVtable {
        destroy: InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_at_page_start_until_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallMarkedAreaAtPageStartUntilCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    408,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                408,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                408,
            ),
            UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest,
                        >::new_inner_pointer_resolution_test_small_marked_area_at_page_start_until_cell_boundary_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 42 * FULL_CELL,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 30,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_at_page_start_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeMarkedAreaAtPageStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                417,
            ),
            UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest>::new_inner_pointer_resolution_test_large_marked_area_at_page_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestLargeMarkedAreaAtPageStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaAtPageStartTestVtable {
        destroy: InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 42 * FULL_CELL,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_at_page_start_until_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeMarkedAreaAtPageStartUntilCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest,
                        >::new_inner_pointer_resolution_test_large_marked_area_at_page_start_until_cell_boundary_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 5 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_starting_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallMarkedAreaStartingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    436,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                436,
            ),
            UniquePtrInnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest>::new_inner_pointer_resolution_test_small_marked_area_starting_at_cell_boundary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 42 * FULL_CELL + 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_starting_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeMarkedAreaStartingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                445,
            ),
            UniquePtrInnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest>::new_inner_pointer_resolution_test_large_marked_area_starting_at_cell_boundary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 3]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 13,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 3,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_ending_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallMarkedAreaEndingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrInnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest>::new_inner_pointer_resolution_test_small_marked_area_ending_at_cell_boundary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 3]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 42 * FULL_CELL + 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 3,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_ending_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeMarkedAreaEndingAtCellBoundary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrInnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest>::new_inner_pointer_resolution_test_large_marked_area_ending_at_cell_boundary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTestVtable {
        destroy: InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 4]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 6 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 25,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_MARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 4,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_two_small_marked_areas_at_cell_boundaries_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoSmallMarkedAreasAtCellBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                476,
            ),
            UniquePtrInnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest>::new_inner_pointer_resolution_test_two_small_marked_areas_at_cell_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest),
    pub setup: unsafe fn(
        *mut InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTestVtable {
        destroy: InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * FULL_CELL,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_area_of_one_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestMarkedAreaOfOneCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkedAreaOfOneCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    489,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                489,
            ),
            UniquePtrInnerPointerResolutionTestMarkedAreaOfOneCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestMarkedAreaOfOneCellTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestMarkedAreaOfOneCellTest>::new_inner_pointer_resolution_test_marked_area_of_one_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreaOfOneCellTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfOneCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestMarkedAreaOfOneCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreaOfOneCellTestVtable {
        destroy: InnerPointerResolutionTestMarkedAreaOfOneCellTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestMarkedAreaOfOneCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestMarkedAreaOfOneCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 17 * FULL_CELL,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: 0,
                                padding: ObjectRequest::PAD_UNMARKED,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_area_of_many_cells_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestMarkedAreaOfManyCellsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkedAreaOfManyCells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                498,
            ),
            UniquePtrInnerPointerResolutionTestMarkedAreaOfManyCellsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestMarkedAreaOfManyCellsTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestMarkedAreaOfManyCellsTest>::new_inner_pointer_resolution_test_marked_area_of_many_cells_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestMarkedAreaOfManyCellsTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionTestMarkedAreaOfManyCellsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestMarkedAreaOfManyCellsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreaOfManyCellsTestVtable {
        destroy: InnerPointerResolutionTestMarkedAreaOfManyCellsTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestMarkedAreaOfManyCellsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestMarkedAreaOfManyCellsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Test with more pages, normal and large.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestTwoPagesTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestTwoPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 5]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 5,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        {
            let mut t = rt::room!([ObjectRequest; 8]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 8,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_two_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestTwoPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    509,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                509,
            ),
            UniquePtrInnerPointerResolutionTestTwoPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestTwoPagesTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestTwoPagesTest>::new_inner_pointer_resolution_test_two_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestTwoPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test with more pages, normal and large.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestTwoPagesTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestTwoPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestTwoPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestTwoPagesTestVtable {
        destroy: InnerPointerResolutionTestTwoPagesTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestTwoPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestTwoPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestOneLargePageTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestOneLargePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 1]);
            rt::temp!(t_2, VectorObjectRequest);
            rt::temp!(t_3, VectorI32Allocator);
            InnerPointerResolutionTest::create_large_objects(t_3.p(), this as *mut InnerPointerResolutionTest, {
                VectorObjectRequest::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<ObjectRequest> {
                        __begin: {
                            t = [ObjectRequest {
                                size: 1 * MB,
                                type_: ObjectRequest::LARGE,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            }];
                            &raw const t
                        } as *const ObjectRequest,
                        __size: 1,
                    },
                );
                t_2.live()
            });
            t_3.live();
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_one_large_page_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestOneLargePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrInnerPointerResolutionTestOneLargePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestOneLargePageTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestOneLargePageTest>::new_inner_pointer_resolution_test_one_large_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestOneLargePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestOneLargePageTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestOneLargePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestOneLargePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestOneLargePageTestVtable {
        destroy: InnerPointerResolutionTestOneLargePageTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestOneLargePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestOneLargePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSeveralLargePagesTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestSeveralLargePagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            rt::temp!(t_3, VectorI32Allocator);
            InnerPointerResolutionTest::create_large_objects(t_3.p(), this as *mut InnerPointerResolutionTest, {
                VectorObjectRequest::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<ObjectRequest> {
                        __begin: {
                            t = [
                                ObjectRequest {
                                    size: 1 * MB,
                                    type_: ObjectRequest::LARGE,
                                    marked: ObjectRequest::UNMARKED,
                                    index_in_cell: -1,
                                    padding: ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: NULL_ADDRESS,
                                },
                                ObjectRequest {
                                    size: 32 * MB,
                                    type_: ObjectRequest::LARGE,
                                    marked: ObjectRequest::MARKED,
                                    index_in_cell: -1,
                                    padding: ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: NULL_ADDRESS,
                                },
                            ];
                            &raw const t
                        } as *const ObjectRequest,
                        __size: 2,
                    },
                );
                t_2.live()
            });
            t_3.live();
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_several_large_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestSeveralLargePagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SeveralLargePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                537,
            ),
            UniquePtrInnerPointerResolutionTestSeveralLargePagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestSeveralLargePagesTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestSeveralLargePagesTest>::new_inner_pointer_resolution_test_several_large_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestSeveralLargePagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestSeveralLargePagesTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestSeveralLargePagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestSeveralLargePagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestSeveralLargePagesTestVtable {
        destroy: InnerPointerResolutionTestSeveralLargePagesTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestSeveralLargePagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestSeveralLargePagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestPagesOfBothKindTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestPagesOfBothKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([ObjectRequest; 5]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 5,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        {
            let mut t = rt::room!([ObjectRequest; 8]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 8,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            rt::temp!(t_3, VectorI32Allocator);
            InnerPointerResolutionTest::create_large_objects(t_3.p(), this as *mut InnerPointerResolutionTest, {
                VectorObjectRequest::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<ObjectRequest> {
                        __begin: {
                            t = [
                                ObjectRequest {
                                    size: 1 * MB,
                                    type_: ObjectRequest::LARGE,
                                    marked: ObjectRequest::UNMARKED,
                                    index_in_cell: -1,
                                    padding: ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: NULL_ADDRESS,
                                },
                                ObjectRequest {
                                    size: 32 * MB,
                                    type_: ObjectRequest::LARGE,
                                    marked: ObjectRequest::MARKED,
                                    index_in_cell: -1,
                                    padding: ObjectRequest::CONSECUTIVE,
                                    page_id: -1,
                                    address: NULL_ADDRESS,
                                },
                            ];
                            &raw const t
                        } as *const ObjectRequest,
                        __size: 2,
                    },
                );
                t_2.live()
            });
            t_3.live();
        }
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_pages_of_both_kind_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestPagesOfBothKindTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PagesOfBothKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    545,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                545,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                545,
            ),
            UniquePtrInnerPointerResolutionTestPagesOfBothKindTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestPagesOfBothKindTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestPagesOfBothKindTest>::new_inner_pointer_resolution_test_pages_of_both_kind_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestPagesOfBothKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestPagesOfBothKindTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestPagesOfBothKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestPagesOfBothKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestPagesOfBothKindTestVtable {
        destroy: InnerPointerResolutionTestPagesOfBothKindTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestPagesOfBothKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestPagesOfBothKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestFreePagesTest {
    pub base: InnerPointerResolutionTest,
}

impl InnerPointerResolutionTestFreePagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let some_normal_page: i32 = {
            let mut t = rt::room!([ObjectRequest; 5]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 10544 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 5,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live())
        };
        {
            let mut t = rt::room!([ObjectRequest; 8]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 128 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 16 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 12 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED_AREA,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 13 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 1 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::FREE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 2 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 15 * TAGGED_SIZE,
                                type_: ObjectRequest::REGULAR,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 8,
                },
            );
            InnerPointerResolutionTest::create_objects_in_page(this as *mut InnerPointerResolutionTest, t_2.live());
        }
        let mut large_pages = rt::room!(VectorI32Allocator);
        {
            let mut t = rt::room!([ObjectRequest; 2]);
            rt::temp!(t_2, VectorObjectRequest);
            VectorObjectRequest::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<ObjectRequest> {
                    __begin: {
                        t = [
                            ObjectRequest {
                                size: 1 * MB,
                                type_: ObjectRequest::LARGE,
                                marked: ObjectRequest::UNMARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                            ObjectRequest {
                                size: 32 * MB,
                                type_: ObjectRequest::LARGE,
                                marked: ObjectRequest::MARKED,
                                index_in_cell: -1,
                                padding: ObjectRequest::CONSECUTIVE,
                                page_id: -1,
                                address: NULL_ADDRESS,
                            },
                        ];
                        &raw const t
                    } as *const ObjectRequest,
                    __size: 2,
                },
            );
            InnerPointerResolutionTest::create_large_objects(
                &raw mut large_pages,
                this as *mut InnerPointerResolutionTest,
                t_2.live(),
            );
        }
        let _large_pages = rt::guard(&raw mut large_pages);
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
        InnerPointerResolutionTest::free_page(this as *mut InnerPointerResolutionTest, some_normal_page);
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
        InnerPointerResolutionTest::free_page(
            this as *mut InnerPointerResolutionTest,
            *VectorI32Allocator::index(&raw mut large_pages, 0),
        );
        InnerPointerResolutionTest::test_all(this as *mut InnerPointerResolutionTest);
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_free_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionTestFreePagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InnerPointerResolutionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    570,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_test(),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                570,
            ),
            SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                570,
            ),
            UniquePtrInnerPointerResolutionTestFreePagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionTestFreePagesTest>>(TestFactoryImplVtable::<InnerPointerResolutionTestFreePagesTest>::new_inner_pointer_resolution_test_free_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionTestFreePagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InnerPointerResolutionTest::construct(this as *mut InnerPointerResolutionTest);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InnerPointerResolutionTest::destroy(this as *mut InnerPointerResolutionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestFreePagesTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest),
    pub setup: unsafe fn(*mut InnerPointerResolutionTestFreePagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionTestFreePagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionTestFreePagesTestVtable {
        destroy: InnerPointerResolutionTestFreePagesTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionTestFreePagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionTestFreePagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    pub base: WithInnerPointerResolutionMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
}

impl InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // Use predictable mode to prevent shrinking new space and releasing unused
        // pages, which this test expects will remain allocated.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).predictable, true);
        rt::object!(manual_gc_scope = ManualGCScope::construct(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)));
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        rt::scoped!(Persistent<v8_data::FixedArray>, weak1 = Persistent::<v8_data::FixedArray>::new());
        rt::scoped!(Persistent<v8_data::FixedArray>, weak2 = Persistent::<v8_data::FixedArray>::new());
        rt::scoped!(Persistent<v8_data::FixedArray>, strong = Persistent::<v8_data::FixedArray>::new());
        let allocator = Heap::memory_allocator(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
        let inner_ptr1: usize;
        let inner_ptr2: usize;
        let inner_ptr3: usize;
        let outside_ptr1: usize;
        let outside_ptr2: usize;
        let page1: *mut MemoryChunk;
        let page2: *mut MemoryChunk;
        {
            let _handle_scope = rt::scoped(
                HandleScope::new(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    >,
                )),
            );
            // Allocate two objects, large enough that they fall in two different young
            // generation pages. Keep weak references to these objects.
            let length = Heap::max_regular_heap_object_size(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), AllocationType::Young).wrapping_sub(<TaggedArrayBase<FixedArray, Object>>::size_for(0)) / TAGGED_SIZE;
            let h1 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, length as u32, AllocationType::Young, AllocationHint::new());
            let h2 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, length as u32, AllocationType::Young, AllocationHint::new());
            PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
                &raw mut weak1.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                &Utils::fixed_array_to_local(h1),
            );
            PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
                &raw mut weak2.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                &Utils::fixed_array_to_local(h2),
            );
            PersistentBase::<v8_data::FixedArray>::set_weak(&raw mut weak1.base);
            PersistentBase::<v8_data::FixedArray>::set_weak(&raw mut weak2.base);
            let obj1 = h1.deref();
            let obj2 = h2.deref();
            page1 = MemoryChunk::from_heap_object::<FixedArray>(obj1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!BasePage::is_large(MemoryChunk::metadata(page1))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            636,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!page1->Metadata()->is_large()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_to_page(page1)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            637,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page1->IsToPage()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            page2 = MemoryChunk::from_heap_object::<FixedArray>(obj2);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!BasePage::is_large(MemoryChunk::metadata(page2))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            639,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!page2->Metadata()->is_large()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_to_page(page2)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            640,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page2->IsToPage()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_ptr::<MemoryChunk>(
                    &raw mut gtest_ar,
                    c"page1".as_ptr(),
                    c"page2".as_ptr(),
                    &raw const page1,
                    &raw const page2,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            641,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Allocate one more object, small enough that it fits in either page1 or
            // page2. Keep a strong reference to this object.
            let h3 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 16, AllocationType::Young, AllocationHint::new());
            PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
                &raw mut strong.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                &Utils::fixed_array_to_local(h3),
            );
            let obj3 = h3.deref();
            let page3 = MemoryChunk::from_heap_object::<FixedArray>(obj3);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(page3 == page1 || page3 == page2),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            649,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page3 == page1 || page3 == page2".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            if page3 == page1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"obj3.address()".as_ptr(),
                        c"obj1.address() + obj1->Size()".as_ptr(),
                        &obj3.base.address(),
                        &obj1.base.address().wrapping_add(HeapObject::size(obj1.arrow() as *const HeapObject) as usize),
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
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                651,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"obj3.address()".as_ptr(),
                        c"obj2.address() + obj2->Size()".as_ptr(),
                        &obj3.base.address(),
                        &obj2.base.address().wrapping_add(HeapObject::size(obj2.arrow() as *const HeapObject) as usize),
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
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                653,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // Keep inner pointers to all objects.
            inner_ptr1 = obj1.base.address().wrapping_add((17 * TAGGED_SIZE) as usize);
            inner_ptr2 = obj2.base.address().wrapping_add((37 * TAGGED_SIZE) as usize);
            inner_ptr3 = obj3.base.address().wrapping_add((7 * TAGGED_SIZE) as usize);
            // Keep pointers to the end of the pages, after the objects.
            outside_ptr1 = BasePage::area_end(MemoryChunk::metadata(page1)).wrapping_sub((3 * TAGGED_SIZE) as usize);
            outside_ptr2 = BasePage::area_end(MemoryChunk::metadata(page2)).wrapping_sub((2 * TAGGED_SIZE) as usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_usize(
                    &raw mut gtest_ar,
                    c"obj1.address() + obj1->Size()".as_ptr(),
                    c"outside_ptr1".as_ptr(),
                    &obj1.base.address().wrapping_add(HeapObject::size(obj1.arrow() as *const HeapObject) as usize),
                    &raw const outside_ptr1,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            664,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_usize(
                    &raw mut gtest_ar,
                    c"obj2.address() + obj2->Size()".as_ptr(),
                    c"outside_ptr2".as_ptr(),
                    &obj2.base.address().wrapping_add(HeapObject::size(obj2.arrow() as *const HeapObject) as usize),
                    &raw const outside_ptr2,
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            665,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if page3 == page1 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_le_usize(
                        &raw mut gtest_ar,
                        c"obj3.address() + obj3->Size()".as_ptr(),
                        c"outside_ptr1".as_ptr(),
                        &obj3.base.address().wrapping_add(HeapObject::size(obj3.arrow() as *const HeapObject) as usize),
                        &raw const outside_ptr1,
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
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                667,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_le_usize(
                        &raw mut gtest_ar,
                        c"obj3.address() + obj3->Size()".as_ptr(),
                        c"outside_ptr2".as_ptr(),
                        &obj3.base.address().wrapping_add(HeapObject::size(obj3.arrow() as *const HeapObject) as usize),
                        &raw const outside_ptr2,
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
                                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                669,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // Ensure the young generation space is iterable.
            MainAllocator::make_linear_allocation_area_iterable(HeapAllocator::new_space_allocator(Heap::allocator(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin))));
            // Inner pointer resolution should work now, finding the objects in the
            // case of the inner pointers.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"obj1.address()".as_ptr(), c"ResolveInnerPointer(inner_ptr1)".as_ptr(), &obj1.base.address(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr1));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            680,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"obj2.address()".as_ptr(), c"ResolveInnerPointer(inner_ptr2)".as_ptr(), &obj2.base.address(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr2));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            681,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"obj3.address()".as_ptr(), c"ResolveInnerPointer(inner_ptr3)".as_ptr(), &obj3.base.address(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr3));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            682,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr1)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr1));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            683,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr2)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr2));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            684,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Start incremental marking and mark the third object.
            let marking = Heap::incremental_marking(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
            if IncrementalMarking::is_stopped(marking) {
                rt::object!(scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(Heap::isolate(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
                GCTracer::start_cycle(Heap::tracer(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), GarbageCollector::MARK_COMPACTOR, GarbageCollectionReason::Testing, c"unit test".as_ptr(), GCTracerMarkingType::Incremental);
                IncrementalMarking::start(
                    marking,
                    GarbageCollector::MARK_COMPACTOR,
                    GarbageCollectionReason::Testing,
                    c"testing".as_ptr(),
                );
            }
            let marking_state = Heap::marking_state(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
            MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark_and_account_live_bytes(
                marking_state as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
                obj3.base,
            );
        }
        // Garbage collection should reclaim the two large objects with the weak
        // references, but not the small one with the strong reference.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak1.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        704,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak1.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak2.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        705,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak2.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!strong.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        706,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!strong.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // The two pages should still be around, in the new space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<MemoryChunk, MemoryChunk>(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr1)".as_ptr(),
                &raw const page1,
                &MemoryAllocator::lookup_chunk_containing_address(allocator, inner_ptr1),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<MemoryChunk, MemoryChunk>(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr2)".as_ptr(),
                &raw const page2,
                &MemoryAllocator::lookup_chunk_containing_address(allocator, inner_ptr2),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        709,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AllocationSpace, AllocationSpace>(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()".as_ptr(),
                &AllocationSpace::NEW_SPACE,
                &BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                    MemoryChunk::metadata(page1),
                ) as *const BasePage),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        711,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AllocationSpace, AllocationSpace>(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()".as_ptr(),
                &AllocationSpace::NEW_SPACE,
                &BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                    MemoryChunk::metadata(page2),
                ) as *const BasePage),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        713,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_from_page(page1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        714,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page1->IsFromPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_from_page(page2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        715,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page2->IsFromPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Inner pointer resolution should work with pointers to unused young
        // generation pages (in case of the scavenger, the two pages are now in the
        // "from" semispace). There are no objects to be found.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr1)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr1));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        720,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr2)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr2));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr3)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr3));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr1)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr1));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr2)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr2));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        724,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Garbage collection once more.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AllocationSpace, AllocationSpace>(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()".as_ptr(),
                &AllocationSpace::NEW_SPACE,
                &BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                    MemoryChunk::metadata(page1),
                ) as *const BasePage),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AllocationSpace, AllocationSpace>(
                &raw mut gtest_ar,
                c"AllocationSpace::NEW_SPACE".as_ptr(),
                c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()".as_ptr(),
                &AllocationSpace::NEW_SPACE,
                &BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                    MemoryChunk::metadata(page2),
                ) as *const BasePage),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        731,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The two pages should still be around, in the new space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<MemoryChunk, MemoryChunk>(
                &raw mut gtest_ar,
                c"page1".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr1)".as_ptr(),
                &raw const page1,
                &MemoryAllocator::lookup_chunk_containing_address(allocator, inner_ptr1),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<MemoryChunk, MemoryChunk>(
                &raw mut gtest_ar,
                c"page2".as_ptr(),
                c"allocator->LookupChunkContainingAddress(inner_ptr2)".as_ptr(),
                &raw const page2,
                &MemoryAllocator::lookup_chunk_containing_address(allocator, inner_ptr2),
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        734,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_to_page(page1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        735,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page1->IsToPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_to_page(page2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        736,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.minor_ms || page2->IsToPage()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Inner pointer resolution should work with pointers to unused young
        // generation pages (in case of the scavenger, the two pages are now in the
        // "to" semispace). There are no objects to be found.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr1)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr1));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr2)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr2));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr3)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr3));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr1)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr1));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(outside_ptr2)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, outside_ptr2));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_unused_regular_young_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionHeapTestUnusedRegularYoungPagesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"InnerPointerResolutionHeapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"UnusedRegularYoungPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_heap_test(),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                602,
            ),
            UniquePtrInnerPointerResolutionHeapTestUnusedRegularYoungPagesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest>,
                >(TestFactoryImplVtable::<
                    InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest,
                >::new_inner_pointer_resolution_heap_test_unused_regular_young_pages_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestUnusedRegularYoungPagesTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTestUnusedRegularYoungPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTestUnusedRegularYoungPagesTestVtable {
        destroy: InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    pub base: WithInnerPointerResolutionMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
}

impl InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)));
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        rt::scoped!(Global<v8_data::FixedArray>, weak = Global::<v8_data::FixedArray>::new());
        let inner_ptr: usize;
        {
            let _scope = rt::scoped(
                HandleScope::new(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    >,
                )),
            );
            // Allocate a large object in the young generation.
            let length: i32 = (1i32 << PAGE_SIZE_BITS).max(2i32.wrapping_mul(Heap::max_regular_heap_object_size(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), AllocationType::Young))) / TAGGED_SIZE;
            let h = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, length as u32, AllocationType::Young, AllocationHint::new());
            PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                &Utils::fixed_array_to_local(h),
            );
            PersistentBase::<v8_data::FixedArray>::set_weak(&raw mut weak.base);
            let obj = h.deref();
            let page = MemoryChunk::from_heap_object::<FixedArray>(obj);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BasePage::is_large(MemoryChunk::metadata(page))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            770,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->Metadata()->is_large()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<AllocationSpace, AllocationSpace>(
                    &raw mut gtest_ar,
                    c"AllocationSpace::NEW_LO_SPACE".as_ptr(),
                    c"SbxCast<MutablePage>(page->Metadata())->owner_identity()".as_ptr(),
                    &AllocationSpace::NEW_LO_SPACE,
                    &BasePage::owner_identity(sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                        MemoryChunk::metadata(page),
                    ) as *const BasePage),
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            772,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*V8_FLAGS.p()).minor_ms.to_bool() || MemoryChunk::is_to_page(page)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            773,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8_flags.minor_ms || page->IsToPage()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Keep inner pointer.
            inner_ptr = obj.base.address().wrapping_add((17 * TAGGED_SIZE) as usize);
            // Inner pointer resolution should work now, finding the object.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"obj.address()".as_ptr(), c"ResolveInnerPointer(inner_ptr)".as_ptr(), &obj.base.address(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr));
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
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            779,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Garbage collection should reclaim the object.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_atomic_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        784,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Inner pointer resolution should work with a pointer to an unused young
        // generation large page. There is no object to be found.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        788,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_unused_large_young_page_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionHeapTestUnusedLargeYoungPageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"InnerPointerResolutionHeapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"UnusedLargeYoungPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    748,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_heap_test(),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                748,
            ),
            UniquePtrInnerPointerResolutionHeapTestUnusedLargeYoungPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionHeapTestUnusedLargeYoungPageTest>>(TestFactoryImplVtable::<InnerPointerResolutionHeapTestUnusedLargeYoungPageTest>::new_inner_pointer_resolution_heap_test_unused_large_young_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestUnusedLargeYoungPageTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionHeapTestUnusedLargeYoungPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTestUnusedLargeYoungPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTestUnusedLargeYoungPageTestVtable {
        destroy: InnerPointerResolutionHeapTestUnusedLargeYoungPageTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTestUnusedLargeYoungPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionHeapTestUnusedLargeYoungPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestLargePageAfterEndTest {
    pub base: WithInnerPointerResolutionMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
}

impl InnerPointerResolutionHeapTestLargePageAfterEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let allocator = Heap::memory_allocator(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
        // Allocate a large page.
        let lo_space = Heap::lo_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<OldLargeObjectSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"lo_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const lo_space,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let size: i32 = 3 * (1 << PAGE_SIZE_BITS) / 2;
        let page = MemoryAllocator::allocate_large_page(
            allocator,
            lo_space as *mut LargeObjectSpace,
            size as usize,
            Executability::NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LargePage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The end of the page area is expected not to coincide with the beginning of
        // the next page.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NormalPage::is_aligned_to_page_size(
                        BasePage::area_end(page as *const BasePage)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        804,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::IsAlignedToPageSize(page->area_end())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Inner pointer resolution after the end of the pare area should work.
        let inner_ptr = BasePage::area_end(page as *const BasePage).wrapping_add(TAGGED_SIZE as usize);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NormalPage::is_aligned_to_page_size(inner_ptr)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        808,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::IsAlignedToPageSize(inner_ptr)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"kNullAddress".as_ptr(), c"ResolveInnerPointer(inner_ptr)".as_ptr(), NULL_ADDRESS_STATIC.p(), &WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::resolve_inner_pointer::<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>>(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, inner_ptr));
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
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                        809,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Deallocate the page.
        MemoryAllocator::free(allocator, MemoryAllocatorFreeMode::Immediately, page as *mut MutablePage);
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_large_page_after_end_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInnerPointerResolutionHeapTestLargePageAfterEndTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"InnerPointerResolutionHeapTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"LargePageAfterEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    791,
                );
                t_2.live()
            },
            get_type_id_inner_pointer_resolution_heap_test(),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_set_up_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                791,
            ),
            SuiteApiResolverInnerPointerResolutionHeapTest::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".as_ptr(),
                791,
            ),
            UniquePtrInnerPointerResolutionHeapTestLargePageAfterEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InnerPointerResolutionHeapTestLargePageAfterEndTest>>(TestFactoryImplVtable::<InnerPointerResolutionHeapTestLargePageAfterEndTest>::new_inner_pointer_resolution_heap_test_large_page_after_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InnerPointerResolutionHeapTestLargePageAfterEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) =
            &raw const INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInnerPointerResolutionMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithInnerPointerResolutionMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionHeapTestLargePageAfterEndTestVtable {
    pub destroy: unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest),
    pub delete: unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest),
    pub set_up: unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest),
    pub tear_down: unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest),
    pub test_body: unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest),
    pub setup:
        unsafe fn(*mut InnerPointerResolutionHeapTestLargePageAfterEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTestLargePageAfterEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InnerPointerResolutionHeapTestLargePageAfterEndTestVtable {
        destroy: InnerPointerResolutionHeapTestLargePageAfterEndTest::destroy,
        delete: |p0| unsafe {
            InnerPointerResolutionHeapTestLargePageAfterEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InnerPointerResolutionHeapTestLargePageAfterEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

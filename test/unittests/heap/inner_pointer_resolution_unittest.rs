// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/inner-pointer-resolution-unittest.cc

use std::ptr;
use crate::include::v8_data;
use crate::include::v8_internal::{MB, NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::include::v8_persistent_handle::{Global, Persistent};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapMutablePage, ne};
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
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeMutablePage;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::logging::check_eq;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{
    AccessMode, AllocationHint, AllocationSpace, AllocationType, Executability, GarbageCollectionReason,
    GarbageCollector, PtrComprCageBase, TAGGED_SIZE, ZAP_VALUE,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::gc_tracer::GCTracerMarkingType;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::OldLargeObjectSpace;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::objects::casting::{cast, sbx_cast_ptr};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_inner_pointer_resolution_heap_test, get_type_id_inner_pointer_resolution_test,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestWithHeapInternalsAndContext, TestWithPlatform,
    WithInternalIsolateMixinWithCppHeap, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_le, expect_le_2, expect_ne, expect_ne_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::base_page::BasePage};

pub const FULL_CELL: i32 = (MarkingBitmap::BITS_PER_CELL as i32).wrapping_mul(TAGGED_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixin<TMixin> {
    pub base: TMixin,
}

rt::derives!([TMixin: Copy] WithInnerPointerResolutionMixin<TMixin>, base: TMixin);

pub type InnerPointerResolutionHeapTest = WithInnerPointerResolutionMixin<TestWithHeapInternalsAndContext>;

impl InnerPointerResolutionHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }

    #[inline]
    pub unsafe fn resolve_inner_pointer(&self, maybe_inner_ptr: usize) -> usize {
        // This can only resolve inner pointers in the regular cage.
        let cage_base = PtrComprCageBase::from_isolate(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
        );
        rt::scoped(ConservativeStackVisitor::new(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            Ptr::null(),
        ))
        .0
        .find_base_ptr(maybe_inner_ptr, cage_base)
    }
}

impl WithInnerPointerResolutionMixin<InternalTestWithIsolate> {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_ISOLATE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }

    #[inline]
    pub unsafe fn resolve_inner_pointer(&self, maybe_inner_ptr: usize) -> usize {
        // This can only resolve inner pointers in the regular cage.
        let cage_base = PtrComprCageBase::from_isolate(self.isolate());
        rt::scoped(ConservativeStackVisitor::new(self.isolate(), Ptr::null()))
            .0
            .find_base_ptr(maybe_inner_ptr, cage_base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInnerPointerResolutionMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub delete: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>),
    pub setup: unsafe fn(*mut WithInnerPointerResolutionMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type InnerPointerResolutionHeapTestVtable = WithInnerPointerResolutionMixinVtable<TestWithHeapInternalsAndContext>;

pub static WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<InnerPointerResolutionHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InnerPointerResolutionHeapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_INNER_POINTER_RESOLUTION_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithInnerPointerResolutionMixinVtable<InternalTestWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInnerPointerResolutionMixinVtable::<InternalTestWithIsolate> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTest {
    pub base: WithInnerPointerResolutionMixin<InternalTestWithIsolate>,
    pub pages: MapMutablePage,
    pub next_page_id: i32,
    pub objects: vector<ObjectRequest, allocator<ObjectRequest>>,
}

rt::derives!(InnerPointerResolutionTest, base: WithInnerPointerResolutionMixin<InternalTestWithIsolate>);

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
    pub unsafe fn construct(&self) {
        WithInnerPointerResolutionMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_VTABLE));
        self.pages.construct();
        self.m().next_page_id = 0;
        self.m().objects = vector::<ObjectRequest, allocator<ObjectRequest>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_VTABLE));
        let begin = self.pages.begin_mut();
        let end = self.pages.end_mut();
        while ne(begin, end) {
            let page = begin.deref().second;
            self.allocator().free(MemoryAllocatorFreeMode::Immediately, page);
            begin.inc();
        }
        self.objects.destroy();
        self.pages.destroy_3::<allocator<TreeNodeMutablePage>>();
        WithInnerPointerResolutionMixin::<InternalTestWithIsolate>::destroy(self);
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.isolate().heap_mut() }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<MemoryAllocator> { self.heap().memory_allocator_mut() }

    // Create, free and lookup pages, normal or large.

    #[inline]
    pub unsafe fn create_normal_page(&self) -> i32 {
        let old_space = self.heap().old_space();
        rt::dcheck!(!old_space.is_null());
        let page =
            self.allocator().allocate_page(AllocationMode::Regular, old_space.cast(), Executability::NOT_EXECUTABLE);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            page.p(),
            NormalPage,
            c"page",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            73
        );
        let page_id = self.next_page_id;
        self.m().next_page_id = page_id.wrapping_add(1);
        // DCHECK_EQ(pages.end(), pages.find(page_id));
        *self.pages.index_copy_3(page_id.p()).m() = page.cast();
        page_id
    }

    #[inline]
    pub unsafe fn create_large_page(&self, size: usize) -> i32 {
        let lo_space = self.heap().lo_space();
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            lo_space.p(),
            OldLargeObjectSpace,
            c"lo_space",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            82
        );
        let page = self.allocator().allocate_large_page(
            lo_space.cast(),
            size,
            Executability::NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            page.p(),
            LargePage,
            c"page",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            85
        );
        let page_id = self.next_page_id;
        self.m().next_page_id = page_id.wrapping_add(1);
        // DCHECK_EQ(pages.end(), pages.find(page_id));
        *self.pages.index_copy_3(page_id.p()).m() = page.cast();
        page_id
    }

    #[inline]
    pub unsafe fn free_page(&self, page_id: i32) {
        rt::dcheck!(0 <= page_id);
        let it = self.pages.find_mut(page_id.p());
        // DCHECK_NE(pages.end(), it);
        self.allocator().free(MemoryAllocatorFreeMode::Immediately, it.arrow().second);
        self.pages.erase_tree_iterator_2(it);
    }

    #[inline]
    pub unsafe fn lookup_page(&self, page_id: i32) -> Ptr<MutablePage> {
        rt::dcheck!(0 <= page_id);
        let it = self.pages.find_mut(page_id.p());
        // DCHECK_NE(pages.end(), it);
        it.arrow().second
    }

    #[inline]
    // DCHECK_LE(0, page_id);
    pub unsafe fn is_page_alive(&self, page_id: i32) -> bool {
        ne(self.pages.find_mut(page_id.p()), self.pages.end_mut())
    }

    /// Creates a list of objects in a page and ensures that the page is iterable.
    #[inline]
    pub unsafe fn create_objects_in_page(&self, objects: Ptr<vector<ObjectRequest, allocator<ObjectRequest>>>) -> i32 {
        let page_id = self.create_normal_page();
        let page = self.lookup_page(page_id);
        let mut ptr = page.area_start();
        for mut object in rt::values(objects.begin().__i, objects.end().__i) {
            rt::dcheck!(ObjectRequest::LARGE != object.type_);
            rt::dcheck!(0 == object.size % TAGGED_SIZE);
            // Check if padding is needed.
            let mut index_in_cell = MarkingBitmap::index_in_cell(MarkingBitmap::address_to_index(ptr)) as i32;
            if object.index_in_cell < 0 {
                object.index_in_cell = index_in_cell;
            } else if object.padding != ObjectRequest::CONSECUTIVE {
                rt::dcheck!(0 <= object.index_in_cell);
                rt::dcheck!(MarkingBitmap::BITS_PER_CELL as i128 > object.index_in_cell as i128);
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
                    rt::dcheck!(ptr <= BasePage::area_end(&*page));
                    self.create_object(pad.p());
                    index_in_cell = MarkingBitmap::index_in_cell(MarkingBitmap::address_to_index(ptr)) as i32;
                }
            }
            // This will fail if the marking bitmap's implementation parameters change
            // (e.g., MarkingBitmap::BITS_PER_CELL) or the size of the page header
            // changes. In this case, the tests will need to be revised accordingly.
            expect_eq!(
                index_in_cell.p(),
                object.index_in_cell.p(),
                i32,
                i32,
                c"index_in_cell",
                c"object.index_in_cell",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                155
            );
            object.page_id = page_id;
            object.address = ptr;
            ptr = ptr.wrapping_add(object.size as usize);
            rt::dcheck!(ptr <= BasePage::area_end(&*page));
            self.create_object(object.p());
        }
        // Create one last object that uses the remaining space on the page; this
        // simulates freeing the page's LAB.
        let remaining_size = page.area_end().wrapping_sub(ptr) as i32;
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
        self.create_object(last.p());
        page_id
    }

    #[inline]
    pub unsafe fn create_large_objects(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        objects: Ptr<vector<ObjectRequest, allocator<ObjectRequest>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        for mut object in rt::values(objects.begin().__i, objects.end().__i) {
            rt::dcheck!(ObjectRequest::LARGE == object.type_);
            let page_id = self.create_large_page(object.size as usize);
            let page = self.lookup_page(page_id);
            object.page_id = page_id;
            object.address = page.area_start();
            check_eq!(
                object.address.wrapping_add(object.size as usize),
                page.area_end(),
                c"object.address + object.size == page->area_end()"
            );
            self.create_object(object.p());
            ret.push_back_copy(page_id);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn create_object(&self, object: Ptr<ObjectRequest>) {
        self.objects.push_back_copy_3(object);
        // "Allocate" (i.e., manually place) the object in the page, set the map
        // and the size.
        match object.type_ {
            ObjectRequest::REGULAR | ObjectRequest::LARGE => {
                rt::dcheck!(2 * TAGGED_SIZE <= object.size);
                let roots = ReadOnlyRoots::from_heap(self.heap());
                let heap_object = HeapObject::from_address(object.address);
                heap_object.set_map_after_allocation(
                    self.heap().isolate(),
                    Tagged::from_tagged_read_only(roots.unchecked_fixed_array_map()),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                let arr = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object);
                arr.set_length(
                    (object.size.wrapping_sub(<TaggedArrayBase<FixedArray, Object>>::size_for(0)) / TAGGED_SIZE) as u32,
                );
                // DCHECK_EQ(object.size, arr->allocated_size());
            }
            ObjectRequest::FREE => {
                self.heap().create_filler_object_at(
                    object.address,
                    object.size,
                    ClearFreedMemoryMode::new(false),
                    optional_2::new(),
                );
            }
            _ => {}
        }
        // Mark the object in the bitmap, if necessary.
        match object.marked {
            ObjectRequest::UNMARKED => {}
            ObjectRequest::MARKED => {
                self.heap().marking_state().try_mark(HeapObject::from_address(object.address));
            }
            ObjectRequest::MARKED_AREA => {
                let page = self.lookup_page(object.page_id);
                page.marking_bitmap_mut().set_range::<{ AccessMode::NON_ATOMIC as i32 }>(
                    MarkingBitmap::address_to_index(object.address),
                    MarkingBitmap::limit_address_to_index(object.address.wrapping_add(object.size as usize)),
                );
            }
            _ => {}
        }
    }

    /// This must be called with a created object and an offset inside it.
    #[inline]
    pub unsafe fn run_test_inside(&self, object: Ptr<ObjectRequest>, offset: i32) {
        rt::dcheck!(0 <= offset);
        rt::dcheck!(object.size > offset);
        let base_ptr = self.resolve_inner_pointer(object.address.wrapping_add(offset as usize));
        let should_return_null = !self.is_page_alive(object.page_id) || object.type_ == ObjectRequest::FREE;
        if should_return_null {
            expect_eq_2!(
                NULL_ADDRESS_STATIC.p(),
                base_ptr.p(),
                usize,
                usize,
                c"kNullAddress",
                c"base_ptr",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                247
            );
        } else {
            expect_eq_2!(
                object.address.p(),
                base_ptr.p(),
                usize,
                usize,
                c"object.address",
                c"base_ptr",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                249
            );
        }
    }

    /// This must be called with an address not contained in any created object.
    #[inline]
    pub unsafe fn run_test_outside(&self, ptr: usize) {
        let base_ptr = self.resolve_inner_pointer(ptr);
        expect_eq_2!(
            NULL_ADDRESS_STATIC.p(),
            base_ptr.p(),
            usize,
            usize,
            c"kNullAddress",
            c"base_ptr",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            256
        );
    }

    #[inline]
    pub unsafe fn test_all(&self) {
        for object in rt::values(self.objects.begin_mut().__i, self.objects.end_mut().__i) {
            self.run_test_inside(object.p(), 0);
            self.run_test_inside(object.p(), 1);
            self.run_test_inside(object.p(), object.size / 2);
            self.run_test_inside(object.p(), object.size.wrapping_sub(1));
        }
        let begin = self.pages.begin_mut();
        let end = self.pages.end_mut();
        while ne(begin, end) {
            let page = begin.deref().second;
            let outside_ptr = page.area_start().wrapping_sub(3);
            rt::dcheck!(BasePage::chunk_address(&*page) <= outside_ptr);
            self.run_test_outside(outside_ptr);
            begin.inc();
        }
        self.run_test_outside(NULL_ADDRESS);
        self.run_test_outside(42);
        if !self.is_zap_page_allocated() {
            self.run_test_outside(ZAP_VALUE);
        }
    }

    #[inline]
    pub unsafe fn is_zap_page_allocated(&self) -> bool {
        !self.allocator().lookup_chunk_containing_address(ZAP_VALUE).is_null()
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
        type_info: ptr::null(),
        slots: InnerPointerResolutionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestEmptyPageTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestEmptyPageTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestEmptyPageTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::<ObjectRequest, allocator<ObjectRequest>>::new()).0,
        ));
        self.test_all();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 291)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 291), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestEmptyPageTest>(TestFactoryImpl::<InnerPointerResolutionTestEmptyPageTest>::new_inner_pointer_resolution_test_empty_page_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestEmptyPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_EMPTY_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestEmptyPageTestVtable {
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

// Tests with some objects laid out randomly.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestNothingMarkedTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestNothingMarkedTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestNothingMarkedTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_nothing_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"NothingMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 298)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 298), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestNothingMarkedTest>(TestFactoryImpl::<InnerPointerResolutionTestNothingMarkedTest>::new_inner_pointer_resolution_test_nothing_marked_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestNothingMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_NOTHING_MARKED_TEST_VTABLE));
        // Tests with some objects laid out randomly.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestNothingMarkedTestVtable {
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
pub struct InnerPointerResolutionTestAllMarkedTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestAllMarkedTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestAllMarkedTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_all_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 313)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 313), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 313), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestAllMarkedTest>(TestFactoryImpl::<InnerPointerResolutionTestAllMarkedTest>::new_inner_pointer_resolution_test_all_marked_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestAllMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_ALL_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestAllMarkedTestVtable {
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
pub struct InnerPointerResolutionTestSomeMarkedTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSomeMarkedTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSomeMarkedTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_some_marked_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SomeMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 328)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 328), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSomeMarkedTest>(TestFactoryImpl::<InnerPointerResolutionTestSomeMarkedTest>::new_inner_pointer_resolution_test_some_marked_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSomeMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_SOME_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSomeMarkedTestVtable {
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
pub struct InnerPointerResolutionTestMarkedAreasTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestMarkedAreasTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestMarkedAreasTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_areas_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkedAreas".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 343), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestMarkedAreasTest>(TestFactoryImpl::<InnerPointerResolutionTestMarkedAreasTest>::new_inner_pointer_resolution_test_marked_areas_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestMarkedAreasTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_MARKED_AREAS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreasTestVtable {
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

// Tests with specific object layout, to cover interesting and corner cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    pub unsafe fn test_body(&self) {
        // Some initial large unmarked object, followed by a small marked object
        // towards the end of the cell.
        // Then three marked objects in the same cell.
        // This marked object is in the next cell.
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_three_marked_objects_in_same_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreeMarkedObjectsInSameCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 360)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 360), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 360), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestThreeMarkedObjectsInSameCellTest>(TestFactoryImpl::<InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest>::new_inner_pointer_resolution_test_three_marked_objects_in_same_cell_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestThreeMarkedObjectsInSameCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_OBJECTS_IN_SAME_CELL_TEST_VTABLE));
        // Tests with specific object layout, to cover interesting and corner cases.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestThreeMarkedObjectsInSameCellTestVtable {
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
pub struct InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestThreeMarkedAreasInSameCellTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    pub unsafe fn test_body(&self) {
        // Some initial large unmarked object, followed by a small marked area
        // towards the end of the cell.
        // Then three marked areas in the same cell.
        // This marked area is in the next cell.
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_three_marked_areas_in_same_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThreeMarkedAreasInSameCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 379)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 379), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 379), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestThreeMarkedAreasInSameCellTest>(TestFactoryImpl::<InnerPointerResolutionTestThreeMarkedAreasInSameCellTest>::new_inner_pointer_resolution_test_three_marked_areas_in_same_cell_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestThreeMarkedAreasInSameCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_THREE_MARKED_AREAS_IN_SAME_CELL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestThreeMarkedAreasInSameCellTestVtable {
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
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[ObjectRequest {
                size: 16 * TAGGED_SIZE,
                type_: ObjectRequest::REGULAR,
                marked: ObjectRequest::UNMARKED,
                index_in_cell: 30,
                padding: ObjectRequest::PAD_MARKED,
                page_id: -1,
                address: NULL_ADDRESS,
            }])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_at_page_start_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallMarkedAreaAtPageStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 399)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 399), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartTest>(TestFactoryImpl::<InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest>::new_inner_pointer_resolution_test_small_marked_area_at_page_start_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaAtPageStartTestVtable {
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
pub struct InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_at_page_start_until_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallMarkedAreaAtPageStartUntilCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 408)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 408), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 408), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest>::new_inner_pointer_resolution_test_small_marked_area_at_page_start_until_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_at_page_start_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeMarkedAreaAtPageStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 417)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 417), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 417), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartTest>(TestFactoryImpl::<InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest>::new_inner_pointer_resolution_test_large_marked_area_at_page_start_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaAtPageStartTestVtable {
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
pub struct InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_at_page_start_until_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeMarkedAreaAtPageStartUntilCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 427), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest>::new_inner_pointer_resolution_test_large_marked_area_at_page_start_until_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_AT_PAGE_START_UNTIL_CELL_BOUNDARY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaAtPageStartUntilCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_starting_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallMarkedAreaStartingAtCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 436)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 436), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 436), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest>::new_inner_pointer_resolution_test_small_marked_area_starting_at_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaStartingAtCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_starting_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeMarkedAreaStartingAtCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 445)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 445), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 445), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest>::new_inner_pointer_resolution_test_large_marked_area_starting_at_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_STARTING_AT_CELL_BOUNDARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaStartingAtCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_small_marked_area_ending_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallMarkedAreaEndingAtCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 454)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 454), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest>::new_inner_pointer_resolution_test_small_marked_area_ending_at_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_SMALL_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSmallMarkedAreaEndingAtCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_large_marked_area_ending_at_cell_boundary_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeMarkedAreaEndingAtCellBoundary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 465), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest>(TestFactoryImpl::<InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest>::new_inner_pointer_resolution_test_large_marked_area_ending_at_cell_boundary_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_LARGE_MARKED_AREA_ENDING_AT_CELL_BOUNDARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestLargeMarkedAreaEndingAtCellBoundaryTestVtable {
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
pub struct InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_two_small_marked_areas_at_cell_boundaries_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSmallMarkedAreasAtCellBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 476), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest>(TestFactoryImpl::<InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest>::new_inner_pointer_resolution_test_two_small_marked_areas_at_cell_boundaries_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_TWO_SMALL_MARKED_AREAS_AT_CELL_BOUNDARIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestTwoSmallMarkedAreasAtCellBoundariesTestVtable {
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
pub struct InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestMarkedAreaOfOneCellTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_area_of_one_cell_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkedAreaOfOneCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 489)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 489), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 489), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestMarkedAreaOfOneCellTest>(TestFactoryImpl::<InnerPointerResolutionTestMarkedAreaOfOneCellTest>::new_inner_pointer_resolution_test_marked_area_of_one_cell_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestMarkedAreaOfOneCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_ONE_CELL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreaOfOneCellTestVtable {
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
pub struct InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestMarkedAreaOfManyCellsTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_marked_area_of_many_cells_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkedAreaOfManyCells".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 498)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 498), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 498), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestMarkedAreaOfManyCellsTest>(TestFactoryImpl::<InnerPointerResolutionTestMarkedAreaOfManyCellsTest>::new_inner_pointer_resolution_test_marked_area_of_many_cells_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestMarkedAreaOfManyCellsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_MARKED_AREA_OF_MANY_CELLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestMarkedAreaOfManyCellsTestVtable {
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

// Test with more pages, normal and large.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerResolutionTestTwoPagesTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestTwoPagesTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestTwoPagesTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_two_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 509)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 509), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 509), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestTwoPagesTest>(TestFactoryImpl::<InnerPointerResolutionTestTwoPagesTest>::new_inner_pointer_resolution_test_two_pages_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestTwoPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_TWO_PAGES_TEST_VTABLE));
        // Test with more pages, normal and large.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestTwoPagesTestVtable {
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
pub struct InnerPointerResolutionTestOneLargePageTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestOneLargePageTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestOneLargePageTest {
    pub unsafe fn test_body(&self) {
        {
            let mut t: [ObjectRequest; 1] = [ObjectRequest {
                size: 1 * MB,
                type_: ObjectRequest::LARGE,
                marked: ObjectRequest::UNMARKED,
                index_in_cell: -1,
                padding: ObjectRequest::CONSECUTIVE,
                page_id: -1,
                address: NULL_ADDRESS,
            }];
            rt::scoped!(vector<ObjectRequest, allocator<ObjectRequest>>, t_2 = vector::from_initializer_list(initializer_list::<ObjectRequest>::of(t.p().raw())));
            rt::object!(vector<i32, allocator<i32>>, t_3 = self.create_large_objects(t_2.p()));
        }
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_one_large_page_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneLargePage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 530), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestOneLargePageTest>(TestFactoryImpl::<InnerPointerResolutionTestOneLargePageTest>::new_inner_pointer_resolution_test_one_large_page_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestOneLargePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_ONE_LARGE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestOneLargePageTestVtable {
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
pub struct InnerPointerResolutionTestSeveralLargePagesTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestSeveralLargePagesTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestSeveralLargePagesTest {
    pub unsafe fn test_body(&self) {
        {
            let mut t: [ObjectRequest; 2] = [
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
            rt::scoped!(vector<ObjectRequest, allocator<ObjectRequest>>, t_2 = vector::from_initializer_list(initializer_list::<ObjectRequest>::of(t.p().raw())));
            rt::object!(vector<i32, allocator<i32>>, t_3 = self.create_large_objects(t_2.p()));
        }
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_several_large_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"SeveralLargePages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 537)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 537), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 537), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestSeveralLargePagesTest>(TestFactoryImpl::<InnerPointerResolutionTestSeveralLargePagesTest>::new_inner_pointer_resolution_test_several_large_pages_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestSeveralLargePagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_SEVERAL_LARGE_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestSeveralLargePagesTestVtable {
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
pub struct InnerPointerResolutionTestPagesOfBothKindTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestPagesOfBothKindTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestPagesOfBothKindTest {
    pub unsafe fn test_body(&self) {
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        {
            let mut t: [ObjectRequest; 2] = [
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
            rt::scoped!(vector<ObjectRequest, allocator<ObjectRequest>>, t_2 = vector::from_initializer_list(initializer_list::<ObjectRequest>::of(t.p().raw())));
            rt::object!(vector<i32, allocator<i32>>, t_3 = self.create_large_objects(t_2.p()));
        }
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_pages_of_both_kind_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"PagesOfBothKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 545)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 545), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 545), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestPagesOfBothKindTest>(TestFactoryImpl::<InnerPointerResolutionTestPagesOfBothKindTest>::new_inner_pointer_resolution_test_pages_of_both_kind_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestPagesOfBothKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_PAGES_OF_BOTH_KIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestPagesOfBothKindTestVtable {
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
pub struct InnerPointerResolutionTestFreePagesTest {
    pub base: InnerPointerResolutionTest,
}

rt::derives!(InnerPointerResolutionTestFreePagesTest, base: InnerPointerResolutionTest);

impl InnerPointerResolutionTestFreePagesTest {
    pub unsafe fn test_body(&self) {
        let some_normal_page = self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        self.create_objects_in_page(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
            ])))
            .0,
        ));
        rt::object!(vector<i32, allocator<i32>>, mut large_pages = self.create_large_objects(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[ObjectRequest { size: 1 * MB, type_: ObjectRequest::LARGE, marked: ObjectRequest::UNMARKED, index_in_cell: -1, padding: ObjectRequest::CONSECUTIVE, page_id: -1, address: NULL_ADDRESS }, ObjectRequest { size: 32 * MB, type_: ObjectRequest::LARGE, marked: ObjectRequest::MARKED, index_in_cell: -1, padding: ObjectRequest::CONSECUTIVE, page_id: -1, address: NULL_ADDRESS }]))).0)));
        self.test_all();
        self.free_page(some_normal_page);
        self.test_all();
        self.free_page(*large_pages.index_mut(0));
        self.test_all();
    }
}

pub static INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_test_free_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreePages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 570)).0), get_type_id_inner_pointer_resolution_test(), SuiteApiResolver::<InnerPointerResolutionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 570), SuiteApiResolver::<InnerPointerResolutionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 570), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionTestFreePagesTest>(TestFactoryImpl::<InnerPointerResolutionTestFreePagesTest>::new_inner_pointer_resolution_test_free_pages_test())).0).release().cast())
    };
}

impl InnerPointerResolutionTestFreePagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_TEST_FREE_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionTestFreePagesTestVtable {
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
pub struct InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    pub base: InnerPointerResolutionHeapTest,
}

rt::derives!(InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest, base: InnerPointerResolutionHeapTest);

impl InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // Use predictable mode to prevent shrinking new space and releasing unused
        // pages, which this test expects will remain allocated.
        V8_FLAGS.predictable.set(true);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            )
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        rt::scoped!(Persistent<v8_data::FixedArray>, weak1 = Persistent::<v8_data::FixedArray>::new());
        rt::scoped!(Persistent<v8_data::FixedArray>, weak2 = Persistent::<v8_data::FixedArray>::new());
        rt::scoped!(Persistent<v8_data::FixedArray>, strong = Persistent::<v8_data::FixedArray>::new());
        let allocator = TestWithHeapInternals::heap(self).memory_allocator_mut();
        let inner_ptr1: usize;
        let inner_ptr2: usize;
        let inner_ptr3: usize;
        let outside_ptr1: usize;
        let outside_ptr2: usize;
        let page1: Ptr<MemoryChunk>;
        let page2: Ptr<MemoryChunk>;
        {
            let _handle_scope = rt::scoped(HandleScope::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            ));
            // Allocate two objects, large enough that they fall in two different young
            // generation pages. Keep weak references to these objects.
            let length = TestWithHeapInternals::heap(self)
                .max_regular_heap_object_size(AllocationType::Young)
                .wrapping_sub(<TaggedArrayBase<FixedArray, Object>>::size_for(0))
                / TAGGED_SIZE;
            let h1 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            let h2 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            weak1.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                Ptr::to(&mut Utils::fixed_array_to_local(h1)),
            );
            weak2.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                Ptr::to(&mut Utils::fixed_array_to_local(h2)),
            );
            weak1.set_weak();
            weak2.set_weak();
            let obj1 = h1.deref();
            let obj2 = h2.deref();
            page1 = MemoryChunk::from_heap_object(obj1);
            expect_true!(
                !page1.metadata().is_large(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"!page1->Metadata()->is_large()",
                636
            );
            expect_true!(
                V8_FLAGS.minor_ms.to_value() || page1.is_to_page(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"v8_flags.minor_ms || page1->IsToPage()",
                637
            );
            page2 = MemoryChunk::from_heap_object(obj2);
            expect_true!(
                !page2.metadata().is_large(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"!page2->Metadata()->is_large()",
                639
            );
            expect_true!(
                V8_FLAGS.minor_ms.to_value() || page2.is_to_page(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"v8_flags.minor_ms || page2->IsToPage()",
                640
            );
            expect_ne!(
                page1.p(),
                page2.p(),
                MemoryChunk,
                c"page1",
                c"page2",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                641
            );
            // Allocate one more object, small enough that it fits in either page1 or
            // page2. Keep a strong reference to this object.
            let h3 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                16,
                AllocationType::Young,
                AllocationHint::new(),
            );
            strong.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                Ptr::to(&mut Utils::fixed_array_to_local(h3)),
            );
            let obj3 = h3.deref();
            let page3 = MemoryChunk::from_heap_object(obj3);
            expect_true!(
                page3 == page1 || page3 == page2,
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"page3 == page1 || page3 == page2",
                649
            );
            if page3 == page1 {
                expect_eq_2!(
                    Ptr::to(&mut obj3.base.address()),
                    Ptr::to(&mut obj1.base.address().wrapping_add(obj1.size() as usize)),
                    usize,
                    usize,
                    c"obj3.address()",
                    c"obj1.address() + obj1->Size()",
                    c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                    651
                );
            } else {
                expect_eq_2!(
                    Ptr::to(&mut obj3.base.address()),
                    Ptr::to(&mut obj2.base.address().wrapping_add(obj2.size() as usize)),
                    usize,
                    usize,
                    c"obj3.address()",
                    c"obj2.address() + obj2->Size()",
                    c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                    653
                );
            }
            // Keep inner pointers to all objects.
            inner_ptr1 = obj1.base.address().wrapping_add((17 * TAGGED_SIZE) as usize);
            inner_ptr2 = obj2.base.address().wrapping_add((37 * TAGGED_SIZE) as usize);
            inner_ptr3 = obj3.base.address().wrapping_add((7 * TAGGED_SIZE) as usize);
            // Keep pointers to the end of the pages, after the objects.
            outside_ptr1 = page1.metadata().area_end().wrapping_sub((3 * TAGGED_SIZE) as usize);
            outside_ptr2 = page2.metadata().area_end().wrapping_sub((2 * TAGGED_SIZE) as usize);
            expect_le!(
                Ptr::to(&mut obj1.base.address().wrapping_add(obj1.size() as usize)),
                outside_ptr1.p(),
                c"obj1.address() + obj1->Size()",
                c"outside_ptr1",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                664
            );
            expect_le!(
                Ptr::to(&mut obj2.base.address().wrapping_add(obj2.size() as usize)),
                outside_ptr2.p(),
                c"obj2.address() + obj2->Size()",
                c"outside_ptr2",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                665
            );
            if page3 == page1 {
                expect_le_2!(
                    Ptr::to(&mut obj3.base.address().wrapping_add(obj3.size() as usize)),
                    outside_ptr1.p(),
                    c"obj3.address() + obj3->Size()",
                    c"outside_ptr1",
                    c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                    667
                );
            } else {
                expect_le_2!(
                    Ptr::to(&mut obj3.base.address().wrapping_add(obj3.size() as usize)),
                    outside_ptr2.p(),
                    c"obj3.address() + obj3->Size()",
                    c"outside_ptr2",
                    c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                    669
                );
            }
            // Ensure the young generation space is iterable.
            TestWithHeapInternals::heap(self).allocator().new_space_allocator().make_linear_allocation_area_iterable();
            // Inner pointer resolution should work now, finding the objects in the
            // case of the inner pointers.
            expect_eq!(
                Ptr::to(&mut obj1.base.address()),
                Ptr::to(&mut self.resolve_inner_pointer(inner_ptr1)),
                usize,
                usize,
                c"obj1.address()",
                c"ResolveInnerPointer(inner_ptr1)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                680
            );
            expect_eq!(
                Ptr::to(&mut obj2.base.address()),
                Ptr::to(&mut self.resolve_inner_pointer(inner_ptr2)),
                usize,
                usize,
                c"obj2.address()",
                c"ResolveInnerPointer(inner_ptr2)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                681
            );
            expect_eq!(
                Ptr::to(&mut obj3.base.address()),
                Ptr::to(&mut self.resolve_inner_pointer(inner_ptr3)),
                usize,
                usize,
                c"obj3.address()",
                c"ResolveInnerPointer(inner_ptr3)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                682
            );
            expect_eq!(
                NULL_ADDRESS_STATIC.p(),
                Ptr::to(&mut self.resolve_inner_pointer(outside_ptr1)),
                usize,
                usize,
                c"kNullAddress",
                c"ResolveInnerPointer(outside_ptr1)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                683
            );
            expect_eq!(
                NULL_ADDRESS_STATIC.p(),
                Ptr::to(&mut self.resolve_inner_pointer(outside_ptr2)),
                usize,
                usize,
                c"kNullAddress",
                c"ResolveInnerPointer(outside_ptr2)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                684
            );
            // Start incremental marking and mark the third object.
            let marking = TestWithHeapInternals::heap(self).incremental_marking();
            if marking.is_stopped() {
                rt::object!(
                    scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                        TestWithHeapInternals::heap(self).isolate(),
                        GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
                    )
                );
                TestWithHeapInternals::heap(self).tracer().start_cycle(
                    GarbageCollector::MARK_COMPACTOR,
                    GarbageCollectionReason::Testing,
                    c"unit test".p(),
                    GCTracerMarkingType::Incremental,
                );
                marking.start(GarbageCollector::MARK_COMPACTOR, GarbageCollectionReason::Testing, c"testing".p());
            }
            let marking_state = TestWithHeapInternals::heap(self).marking_state();
            marking_state.try_mark_and_account_live_bytes(obj3.base);
        }
        // Garbage collection should reclaim the two large objects with the weak
        // references, but not the small one with the strong reference.
        TestWithHeapInternals::invoke_atomic_minor_gc(self);
        expect_true!(
            weak1.is_empty(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"weak1.IsEmpty()",
            704
        );
        expect_true!(
            weak2.is_empty(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"weak2.IsEmpty()",
            705
        );
        expect_true!(
            !strong.is_empty(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"!strong.IsEmpty()",
            706
        );
        // The two pages should still be around, in the new space.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, ()>(c"page1".p(), c"allocator->LookupChunkContainingAddress(inner_ptr1)".p(), page1.p(), Ptr::to(&mut allocator.lookup_chunk_containing_address(inner_ptr1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(),
                        708,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, ()>(c"page2".p(), c"allocator->LookupChunkContainingAddress(inner_ptr2)".p(), page2.p(), Ptr::to(&mut allocator.lookup_chunk_containing_address(inner_ptr2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(),
                        709,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut AllocationSpace::NEW_SPACE),
            Ptr::to(&mut sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(page1.metadata()).owner_identity()),
            AllocationSpace,
            AllocationSpace,
            c"AllocationSpace::NEW_SPACE",
            c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            711
        );
        expect_eq!(
            Ptr::to(&mut AllocationSpace::NEW_SPACE),
            Ptr::to(&mut sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(page2.metadata()).owner_identity()),
            AllocationSpace,
            AllocationSpace,
            c"AllocationSpace::NEW_SPACE",
            c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            713
        );
        expect_true!(
            V8_FLAGS.minor_ms.to_value() || page1.is_from_page(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"v8_flags.minor_ms || page1->IsFromPage()",
            714
        );
        expect_true!(
            V8_FLAGS.minor_ms.to_value() || page2.is_from_page(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"v8_flags.minor_ms || page2->IsFromPage()",
            715
        );
        // Inner pointer resolution should work with pointers to unused young
        // generation pages (in case of the scavenger, the two pages are now in the
        // "from" semispace). There are no objects to be found.
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr1)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr1)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            720
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr2)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr2)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            721
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr3)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr3)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            722
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(outside_ptr1)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(outside_ptr1)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            723
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(outside_ptr2)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(outside_ptr2)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            724
        );
        // Garbage collection once more.
        TestWithHeapInternals::invoke_atomic_minor_gc(self);
        expect_eq!(
            Ptr::to(&mut AllocationSpace::NEW_SPACE),
            Ptr::to(&mut sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(page1.metadata()).owner_identity()),
            AllocationSpace,
            AllocationSpace,
            c"AllocationSpace::NEW_SPACE",
            c"SbxCast<MutablePage>(page1->Metadata())->owner_identity()",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            729
        );
        expect_eq!(
            Ptr::to(&mut AllocationSpace::NEW_SPACE),
            Ptr::to(&mut sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(page2.metadata()).owner_identity()),
            AllocationSpace,
            AllocationSpace,
            c"AllocationSpace::NEW_SPACE",
            c"SbxCast<MutablePage>(page2->Metadata())->owner_identity()",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            731
        );
        // The two pages should still be around, in the new space.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, ()>(c"page1".p(), c"allocator->LookupChunkContainingAddress(inner_ptr1)".p(), page1.p(), Ptr::to(&mut allocator.lookup_chunk_containing_address(inner_ptr1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(),
                        733,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, ()>(c"page2".p(), c"allocator->LookupChunkContainingAddress(inner_ptr2)".p(), page2.p(), Ptr::to(&mut allocator.lookup_chunk_containing_address(inner_ptr2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(),
                        734,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(
            V8_FLAGS.minor_ms.to_value() || page1.is_to_page(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"v8_flags.minor_ms || page1->IsToPage()",
            735
        );
        expect_true!(
            V8_FLAGS.minor_ms.to_value() || page2.is_to_page(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"v8_flags.minor_ms || page2->IsToPage()",
            736
        );
        // Inner pointer resolution should work with pointers to unused young
        // generation pages (in case of the scavenger, the two pages are now in the
        // "to" semispace). There are no objects to be found.
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr1)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr1)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            741
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr2)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr2)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            742
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr3)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr3)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            743
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(outside_ptr1)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(outside_ptr1)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            744
        );
        expect_eq_2!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(outside_ptr2)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(outside_ptr2)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            745
        );
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_unused_regular_young_pages_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedRegularYoungPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 602)).0), get_type_id_inner_pointer_resolution_heap_test(), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 602), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 602), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionHeapTestUnusedRegularYoungPagesTest>(TestFactoryImpl::<InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest>::new_inner_pointer_resolution_heap_test_unused_regular_young_pages_test())).0).release().cast())
    };
}

impl InnerPointerResolutionHeapTestUnusedRegularYoungPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_REGULAR_YOUNG_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionHeapTestUnusedRegularYoungPagesTestVtable {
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
pub struct InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    pub base: InnerPointerResolutionHeapTest,
}

rt::derives!(InnerPointerResolutionHeapTestUnusedLargeYoungPageTest, base: InnerPointerResolutionHeapTest);

impl InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            )
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        rt::scoped!(Global<v8_data::FixedArray>, weak = Global::<v8_data::FixedArray>::new());
        let inner_ptr: usize;
        {
            let _scope = rt::scoped(HandleScope::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            ));
            // Allocate a large object in the young generation.
            let length: i32 =
                (1i32 << PAGE_SIZE_BITS).max(2i32.wrapping_mul(
                    TestWithHeapInternals::heap(self).max_regular_heap_object_size(AllocationType::Young),
                )) / TAGGED_SIZE;
            let h = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                Ptr::to(&mut Utils::fixed_array_to_local(h)),
            );
            weak.set_weak();
            let obj = h.deref();
            let page = MemoryChunk::from_heap_object(obj);
            expect_true!(
                page.metadata().is_large(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"page->Metadata()->is_large()",
                770
            );
            expect_eq!(
                Ptr::to(&mut AllocationSpace::NEW_LO_SPACE),
                Ptr::to(&mut sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(page.metadata()).owner_identity()),
                AllocationSpace,
                AllocationSpace,
                c"AllocationSpace::NEW_LO_SPACE",
                c"SbxCast<MutablePage>(page->Metadata())->owner_identity()",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                772
            );
            expect_true!(
                V8_FLAGS.minor_ms.to_value() || page.is_to_page(),
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                c"v8_flags.minor_ms || page->IsToPage()",
                773
            );
            // Keep inner pointer.
            inner_ptr = obj.base.address().wrapping_add((17 * TAGGED_SIZE) as usize);
            // Inner pointer resolution should work now, finding the object.
            expect_eq_2!(
                Ptr::to(&mut obj.base.address()),
                Ptr::to(&mut self.resolve_inner_pointer(inner_ptr)),
                usize,
                usize,
                c"obj.address()",
                c"ResolveInnerPointer(inner_ptr)",
                c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
                779
            );
        }
        // Garbage collection should reclaim the object.
        TestWithHeapInternals::invoke_atomic_minor_gc(self);
        expect_true!(
            weak.is_empty(),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"weak.IsEmpty()",
            784
        );
        // Inner pointer resolution should work with a pointer to an unused young
        // generation large page. There is no object to be found.
        expect_eq_2!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            788
        );
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_unused_large_young_page_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedLargeYoungPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 748)).0), get_type_id_inner_pointer_resolution_heap_test(), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 748), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 748), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionHeapTestUnusedLargeYoungPageTest>(TestFactoryImpl::<InnerPointerResolutionHeapTestUnusedLargeYoungPageTest>::new_inner_pointer_resolution_heap_test_unused_large_young_page_test())).0).release().cast())
    };
}

impl InnerPointerResolutionHeapTestUnusedLargeYoungPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_HEAP_TEST_UNUSED_LARGE_YOUNG_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionHeapTestUnusedLargeYoungPageTestVtable {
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
pub struct InnerPointerResolutionHeapTestLargePageAfterEndTest {
    pub base: InnerPointerResolutionHeapTest,
}

rt::derives!(InnerPointerResolutionHeapTestLargePageAfterEndTest, base: InnerPointerResolutionHeapTest);

impl InnerPointerResolutionHeapTestLargePageAfterEndTest {
    pub unsafe fn test_body(&self) {
        let allocator = TestWithHeapInternals::heap(self).memory_allocator_mut();
        // Allocate a large page.
        let lo_space = TestWithHeapInternals::heap(self).lo_space();
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            lo_space.p(),
            OldLargeObjectSpace,
            c"lo_space",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            796
        );
        let size: i32 = 3 * (1 << PAGE_SIZE_BITS) / 2;
        let page = allocator.allocate_large_page(
            lo_space.cast(),
            size as usize,
            Executability::NOT_EXECUTABLE,
            AllocationHint::new(),
        );
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            page.p(),
            LargePage,
            c"page",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            800
        );
        // The end of the page area is expected not to coincide with the beginning of
        // the next page.
        expect_false!(
            NormalPage::is_aligned_to_page_size(page.area_end()),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"NormalPage::IsAlignedToPageSize(page->area_end())",
            804
        );
        // Inner pointer resolution after the end of the pare area should work.
        let inner_ptr = page.area_end().wrapping_add(TAGGED_SIZE as usize);
        expect_false!(
            NormalPage::is_aligned_to_page_size(inner_ptr),
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            c"NormalPage::IsAlignedToPageSize(inner_ptr)",
            808
        );
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut self.resolve_inner_pointer(inner_ptr)),
            usize,
            usize,
            c"kNullAddress",
            c"ResolveInnerPointer(inner_ptr)",
            c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc",
            809
        );
        // Deallocate the page.
        allocator.free(MemoryAllocatorFreeMode::Immediately, page.cast());
    }
}

pub static INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inner_pointer_resolution_heap_test_large_page_after_end_test_test_info() {
    *INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InnerPointerResolutionHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargePageAfterEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 791)).0), get_type_id_inner_pointer_resolution_heap_test(), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 791), SuiteApiResolver::<InnerPointerResolutionHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/inner-pointer-resolution-unittest.cc".p(), 791), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInnerPointerResolutionHeapTestLargePageAfterEndTest>(TestFactoryImpl::<InnerPointerResolutionHeapTestLargePageAfterEndTest>::new_inner_pointer_resolution_heap_test_large_page_after_end_test())).0).release().cast())
    };
}

impl InnerPointerResolutionHeapTestLargePageAfterEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InnerPointerResolutionHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INNER_POINTER_RESOLUTION_HEAP_TEST_LARGE_PAGE_AFTER_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InnerPointerResolutionHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: InnerPointerResolutionHeapTestLargePageAfterEndTestVtable {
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

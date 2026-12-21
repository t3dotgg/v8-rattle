// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/conservative-stack-visitor-unittest.cc

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS_STATIC;
use crate::lib::memory::{
    UniquePtrConservativeStackVisitorTestDirectBasePointerTest, UniquePtrConservativeStackVisitorTestHalfWord1Test,
    UniquePtrConservativeStackVisitorTestHalfWord2Test, UniquePtrConservativeStackVisitorTestInnerHalfWord1Test,
    UniquePtrConservativeStackVisitorTestInnerHalfWord2Test, UniquePtrConservativeStackVisitorTestInnerPointerTest,
    UniquePtrConservativeStackVisitorTestTaggedBasePointerTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::CompleteSweepingReason;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u32_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{TestWithHeapInternalsAndContext, WithInternalIsolateMixinWithCppHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_ne_3, expect_ne_5, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// clang-format off
pub type Enum = i32;
pub const REGULAR_OBJECT: Enum = 0;
pub const CODE_OBJECT: Enum = 1;
pub const TRUSTED_OBJECT: Enum = 2;
pub const NUMBER_OF_OBJECTS: Enum = 3;

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor {
    pub base: RootVisitor,
    pub rng: Ptr<RandomNumberGenerator>,
    /// Some heap objects that we want to check if they are visited or not.
    pub the_object: [TaggedHeapObject; NUMBER_OF_OBJECTS as usize],
    /// Have the objects been found?
    pub found: [bool; NUMBER_OF_OBJECTS as usize],
}

rt::derives!(RecordingVisitor, base: RootVisitor);
// The code object's size is `OBJECT_SIZE` bytes and the maximum offset for
// inner pointers should fall inside.
const _: () = assert!(RecordingVisitor::MAX_INNER_POINTER_OFFSET < RecordingVisitor::SIZE);

impl RecordingVisitor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RecordingVisitorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline(never)]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            rng: isolate.random_number_generator(),
            the_object: {
                let mut v = rt::room!([TaggedHeapObject; 3]);
                rt::construct_array(v.p().cast::<TaggedHeapObject>(), rt::len(v.p()), |e_2| {
                    *e_2.m() = TaggedHeapObject::new()
                });
                v
            },
            found: rt::room!([bool; 3]),
        };
        this.vptr = Ptr::new(rt::table!(RECORDING_VISITOR_VTABLE));
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Allocate some regular object.
        this.the_object[REGULAR_OBJECT as usize] = this.allocate_regular_object(isolate, Self::SIZE as u32).base;
        // Allocate a code object.
        this.the_object[CODE_OBJECT as usize] = this.allocate_code_object(isolate, Self::SIZE as u32).base;
        // Allocate a trusted object.
        this.the_object[TRUSTED_OBJECT as usize] = this.allocate_trusted_object(isolate, Self::SIZE as u32).base;
        // Mark the objects as not found;
        for i in 0..NUMBER_OF_OBJECTS {
            *this.found.p().cast::<bool>().offset(i as isize).m() = false;
        }
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let current = start;
        while current.ne(end.base) {
            for i in 0..NUMBER_OF_OBJECTS {
                if current.deref().ptr() == self.the_object.p().cast::<TaggedHeapObject>().offset(i as isize).base.ptr()
                {
                    *self.found.p().cast::<bool>().offset(i as isize).m() = true;
                }
            }
            current.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, NUMBER_OF_OBJECTS);
    pub unsafe fn found(&self, index: i32) -> bool { *self.found.p().cast::<bool>().offset(index as isize) }

    #[inline]
    pub unsafe fn base_address(&self, index: i32) -> usize { self.the_object(index).address() }

    #[inline]
    pub unsafe fn tagged_address(&self, index: i32) -> usize { self.the_object(index).base.ptr() }

    #[inline]
    pub unsafe fn inner_address(&self, index: i32) -> usize {
        let offset: i32 = 1i32.wrapping_add(self.rng.next_int_with_max(Self::MAX_INNER_POINTER_OFFSET));
        rt::dcheck!(0 <= offset);
        rt::dcheck!(offset <= Self::MAX_INNER_POINTER_OFFSET);
        self.base_address(index).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn compr_address(&self, index: i32) -> u32 {
        V8HeapCompressionScheme::compress_any(self.base_address(index))
    }

    #[inline]
    pub unsafe fn compr_inner(&self, index: i32) -> u32 {
        V8HeapCompressionScheme::compress_any(self.inner_address(index))
    }

    pub const SIZE: i32 = 256;

    pub const MAX_INNER_POINTER_OFFSET: i32 = 17 * TAGGED_SIZE;

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, NUMBER_OF_OBJECTS);
    pub unsafe fn the_object(&self, index: i32) -> TaggedHeapObject {
        *self.the_object.p().cast::<TaggedHeapObject>().offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocate_regular_object(&self, isolate: Ptr<Isolate>, size: u32) -> Tagged<FixedArray> {
        isolate.factory().new_fixed_array(size, AllocationType::Old, AllocationHint::new()).deref()
    }

    #[inline]
    pub unsafe fn allocate_code_object(&self, isolate: Ptr<Isolate>, size: u32) -> Tagged<InstructionStream> {
        rt::object!(
            assm = Assembler::construct_zone(
                Ptr::to(&mut variant_3::<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>::new::<
                    _,
                    Ptr<AccountingAllocator>,
                >(isolate.allocator())),
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                unique_ptr::new()
            )
        );
        for _ in 0..size {
            assm.nop(); // supported on all architectures
        }
        let mut desc = CodeDesc::new();
        assm.get_code_isolate(isolate, desc.p());
        let code: Tagged<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            t.build().deref()
        };
        code.instruction_stream()
    }

    #[inline]
    pub unsafe fn allocate_trusted_object(&self, isolate: Ptr<Isolate>, size: u32) -> Tagged<TrustedFixedArray> {
        isolate.factory().new_trusted_fixed_array(size, AllocationType::Trusted).deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitorVtable {
    pub destroy: unsafe fn(*mut RecordingVisitor),
    pub delete: unsafe fn(*mut RecordingVisitor),
    pub visit_root_pointers: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RecordingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut RecordingVisitor, u32),
    pub collector: unsafe fn(*const RecordingVisitor) -> i32,
}

pub static RECORDING_VISITOR_VTABLE: rt::Const<(rt::VTable<RecordingVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RecordingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
    },
},));

// In the following, we avoid negative tests, i.e., tests checking that objects
// are not visited when there are no pointers to them on the stack. Such tests
// are generally fragile and could fail on some platforms because of unforeseen
// compiler optimizations. In general we cannot ensure in a portable way that
// no pointer remained on the stack (or in some register) after the
// initialization of RecordingVisitor and until the invocation of
// Stack::IteratePointers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestDirectBasePointerTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestDirectBasePointerTest, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestDirectBasePointerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            )
        );
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: usize = 0;
            rt::store_volatile(regular_ptr.p(), recorder.base_address(REGULAR_OBJECT));
            let mut code_ptr: usize = 0;
            rt::store_volatile(code_ptr.p(), recorder.base_address(CODE_OBJECT));
            let mut trusted_ptr: usize = 0;
            rt::store_volatile(trusted_ptr.p(), recorder.base_address(TRUSTED_OBJECT));
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), regular_ptr.p(), c"regular_ptr", 150);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), code_ptr.p(), c"code_ptr", 151);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), trusted_ptr.p(), 152);
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            156
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            157
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            158
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DirectBasePointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 132), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestDirectBasePointerTest>(TestFactoryImpl::<ConservativeStackVisitorTestDirectBasePointerTest>::new_conservative_stack_visitor_test_direct_base_pointer_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestDirectBasePointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_DIRECT_BASE_POINTER_TEST_VTABLE));
        // In the following, we avoid negative tests, i.e., tests checking that objects
        // are not visited when there are no pointers to them on the stack. Such tests
        // are generally fragile and could fail on some platforms because of unforeseen
        // compiler optimizations. In general we cannot ensure in a portable way that
        // no pointer remained on the stack (or in some register) after the
        // initialization of RecordingVisitor and until the invocation of
        // Stack::IteratePointers.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestDirectBasePointerTestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestDirectBasePointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_DIRECT_BASE_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestDirectBasePointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestDirectBasePointerTestVtable {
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
pub struct ConservativeStackVisitorTestTaggedBasePointerTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestTaggedBasePointerTest, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestTaggedBasePointerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: usize = 0;
            rt::store_volatile(regular_ptr.p(), recorder.tagged_address(REGULAR_OBJECT));
            let mut code_ptr: usize = 0;
            rt::store_volatile(code_ptr.p(), recorder.tagged_address(CODE_OBJECT));
            let mut trusted_ptr: usize = 0;
            rt::store_volatile(trusted_ptr.p(), recorder.tagged_address(TRUSTED_OBJECT));
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), regular_ptr.p(), c"regular_ptr", 178);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), code_ptr.p(), c"code_ptr", 179);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), trusted_ptr.p(), 180);
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            184
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            185
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            186
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_tagged_base_pointer_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TaggedBasePointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 161), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestTaggedBasePointerTest>(TestFactoryImpl::<ConservativeStackVisitorTestTaggedBasePointerTest>::new_conservative_stack_visitor_test_tagged_base_pointer_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestTaggedBasePointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestTaggedBasePointerTestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestTaggedBasePointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestTaggedBasePointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestTaggedBasePointerTestVtable {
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
pub struct ConservativeStackVisitorTestInnerPointerTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestInnerPointerTest, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestInnerPointerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: usize = 0;
            rt::store_volatile(regular_ptr.p(), recorder.inner_address(REGULAR_OBJECT));
            let mut code_ptr: usize = 0;
            rt::store_volatile(code_ptr.p(), recorder.inner_address(CODE_OBJECT));
            let mut trusted_ptr: usize = 0;
            rt::store_volatile(trusted_ptr.p(), recorder.inner_address(TRUSTED_OBJECT));
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), regular_ptr.p(), c"regular_ptr", 206);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), code_ptr.p(), c"code_ptr", 207);
            expect_ne_5!(NULL_ADDRESS_STATIC.p(), trusted_ptr.p(), 208);
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            212
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            213
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            214
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_pointer_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InnerPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 189)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 189), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestInnerPointerTest>(TestFactoryImpl::<ConservativeStackVisitorTestInnerPointerTest>::new_conservative_stack_visitor_test_inner_pointer_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestInnerPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerPointerTestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestInnerPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestInnerPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestInnerPointerTestVtable {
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
pub struct ConservativeStackVisitorTestHalfWord1Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestHalfWord1Test, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestHalfWord1Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(regular_ptr.p(), [recorder.compr_address(REGULAR_OBJECT), 0]);
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(code_ptr.p(), [recorder.compr_address(CODE_OBJECT), 0]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(trusted_ptr.p(), [recorder.compr_address(TRUSTED_OBJECT), 0]);
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_3!(Ptr::to(&mut 0), regular_ptr[0].p(), c"regular_ptr[0]", 238);
            expect_ne_3!(Ptr::to(&mut 0), code_ptr[0].p(), c"code_ptr[0]", 239);
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32_2(c"static_cast<uint32_t>(0)".p(), c"trusted_ptr[0]".p(), Ptr::to(&mut 0), trusted_ptr[0].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(),
                        240,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            244
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            245
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            246
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_half_word1_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"HalfWord1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 219), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestHalfWord1Test>(TestFactoryImpl::<ConservativeStackVisitorTestHalfWord1Test>::new_conservative_stack_visitor_test_half_word1_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestHalfWord1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestHalfWord1TestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestHalfWord1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestHalfWord1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestHalfWord1TestVtable {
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
pub struct ConservativeStackVisitorTestHalfWord2Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestHalfWord2Test, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestHalfWord2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(regular_ptr.p(), [0u32, recorder.compr_address(REGULAR_OBJECT)]);
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(code_ptr.p(), [0u32, recorder.compr_address(CODE_OBJECT)]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(trusted_ptr.p(), [0u32, recorder.compr_address(TRUSTED_OBJECT)]);
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_3!(Ptr::to(&mut 0), regular_ptr[1].p(), c"regular_ptr[1]", 268);
            expect_ne_3!(Ptr::to(&mut 0), code_ptr[1].p(), c"code_ptr[1]", 269);
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32_2(c"static_cast<uint32_t>(0)".p(), c"trusted_ptr[1]".p(), Ptr::to(&mut 0), trusted_ptr[1].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(),
                        270,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            274
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            275
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            276
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_half_word2_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"HalfWord2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 249), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestHalfWord2Test>(TestFactoryImpl::<ConservativeStackVisitorTestHalfWord2Test>::new_conservative_stack_visitor_test_half_word2_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestHalfWord2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestHalfWord2TestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestHalfWord2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestHalfWord2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestHalfWord2TestVtable {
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
pub struct ConservativeStackVisitorTestInnerHalfWord1Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestInnerHalfWord1Test, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestInnerHalfWord1Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(regular_ptr.p(), [recorder.compr_inner(REGULAR_OBJECT), 0]);
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(code_ptr.p(), [recorder.compr_inner(CODE_OBJECT), 0]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(trusted_ptr.p(), [recorder.compr_inner(TRUSTED_OBJECT), 0]);
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_3!(Ptr::to(&mut 0), regular_ptr[0].p(), c"regular_ptr[0]", 298);
            expect_ne_3!(Ptr::to(&mut 0), code_ptr[0].p(), c"code_ptr[0]", 299);
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32_2(c"static_cast<uint32_t>(0)".p(), c"trusted_ptr[0]".p(), Ptr::to(&mut 0), trusted_ptr[0].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(),
                        300,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            304
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            305
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            306
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_half_word1_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InnerHalfWord1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 279)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 279), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestInnerHalfWord1Test>(TestFactoryImpl::<ConservativeStackVisitorTestInnerHalfWord1Test>::new_conservative_stack_visitor_test_inner_half_word1_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestInnerHalfWord1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerHalfWord1TestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestInnerHalfWord1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestInnerHalfWord1TestVtable {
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
pub struct ConservativeStackVisitorTestInnerHalfWord2Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ConservativeStackVisitorTestInnerHalfWord2Test, base: TestWithHeapInternalsAndContext);

impl ConservativeStackVisitorTestInnerHalfWord2Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>, recorder = make_unique::<_, unique_ptr<RecordingVisitor, default_delete<RecordingVisitor>>>(RecordingVisitor::new(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))));
        // Ensure the heap is iterable before CSS.
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        TestWithHeapInternals::heap(self).make_heap_iterable(CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(regular_ptr.p(), [0u32, recorder.compr_inner(REGULAR_OBJECT)]);
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(code_ptr.p(), [0u32, recorder.compr_inner(CODE_OBJECT)]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(trusted_ptr.p(), [0u32, recorder.compr_inner(TRUSTED_OBJECT)]);
            let mut stack_visitor = ConservativeStackVisitor::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                recorder.get().cast(),
            );
            TestWithHeapInternals::heap(self).stack_mut().iterate_pointers_for_testing(stack_visitor.base.base.p());
            // Make sure to keep the pointers alive.
            expect_ne_3!(Ptr::to(&mut 0), regular_ptr[1].p(), c"regular_ptr[1]", 328);
            expect_ne_3!(Ptr::to(&mut 0), code_ptr[1].p(), c"code_ptr[1]", 329);
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32_2(c"static_cast<uint32_t>(0)".p(), c"trusted_ptr[1]".p(), Ptr::to(&mut 0), trusted_ptr[1].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(),
                        330,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // The objects should have been visited.
        expect_true!(
            recorder.found(REGULAR_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kRegularObject)",
            334
        );
        expect_true!(
            recorder.found(CODE_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kCodeObject)",
            335
        );
        expect_true_2!(
            recorder.found(TRUSTED_OBJECT),
            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc",
            c"recorder->found(kTrustedObject)",
            336
        );
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_half_word2_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeStackVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InnerHalfWord2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 309), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeStackVisitorTestInnerHalfWord2Test>(TestFactoryImpl::<ConservativeStackVisitorTestInnerHalfWord2Test>::new_conservative_stack_visitor_test_inner_half_word2_test())).0).release().cast())
    };
}

impl ConservativeStackVisitorTestInnerHalfWord2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerHalfWord2TestVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test),
    pub set_up: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test),
    pub tear_down: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test),
    pub test_body: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test),
    pub setup: unsafe fn(*mut ConservativeStackVisitorTestInnerHalfWord2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTestInnerHalfWord2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorTestInnerHalfWord2TestVtable {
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

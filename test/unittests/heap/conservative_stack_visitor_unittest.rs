// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/conservative-stack-visitor-unittest.cc

use crate::include::v8_internal::NULL_ADDRESS_STATIC;
use crate::lib::memory::{
    UniquePtrAssemblerBuffer, UniquePtrConservativeStackVisitorTestDirectBasePointerTest,
    UniquePtrConservativeStackVisitorTestHalfWord1Test, UniquePtrConservativeStackVisitorTestHalfWord2Test,
    UniquePtrConservativeStackVisitorTestInnerHalfWord1Test, UniquePtrConservativeStackVisitorTestInnerHalfWord2Test,
    UniquePtrConservativeStackVisitorTestInnerPointerTest, UniquePtrConservativeStackVisitorTestTaggedBasePointerTest,
    UniquePtrRecordingVisitor, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::variant_2;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{CompleteSweepingReason, Heap};
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_u32_2, cmp_helper_ne_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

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
    pub rng: *mut RandomNumberGenerator,
    /// Some heap objects that we want to check if they are visited or not.
    pub the_object: [TaggedHeapObject; NUMBER_OF_OBJECTS as usize],
    /// Have the objects been found?
    pub found: [bool; NUMBER_OF_OBJECTS as usize],
}
// The code object's size is `OBJECT_SIZE` bytes and the maximum offset for
// inner pointers should fall inside.
const _: () = assert!(RecordingVisitor::MAX_INNER_POINTER_OFFSET < RecordingVisitor::SIZE);

impl RecordingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline(never)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            rng: Isolate::random_number_generator(isolate),
            the_object: {
                let mut v = rt::room!([TaggedHeapObject; 3]);
                rt::construct_array(&raw mut v as *mut TaggedHeapObject, rt::len(&raw const v), |e_2| {
                    *e_2 = TaggedHeapObject::new()
                });
                v
            },
            found: rt::room!([bool; 3]),
        };
        this.base.vptr = &raw const RECORDING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Allocate some regular object.
        this.the_object[0] = Self::allocate_regular_object(&raw mut this, isolate, Self::SIZE as u32).base;
        // Allocate a code object.
        this.the_object[1] = Self::allocate_code_object(&raw mut this, isolate, Self::SIZE as u32).base;
        // Allocate a trusted object.
        this.the_object[2] = Self::allocate_trusted_object(&raw mut this, isolate, Self::SIZE as u32).base;
        // Mark the objects as not found;
        for i in 0..NUMBER_OF_OBJECTS {
            *(&raw mut this.found as *mut bool).offset(i as isize) = false;
        }
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.ne(end.base) {
            for i in 0..NUMBER_OF_OBJECTS {
                if current.deref().base.ptr()
                    == (*(&raw mut (*this).the_object as *mut TaggedHeapObject).offset(i as isize)).base.ptr()
                {
                    *(&raw mut (*this).found as *mut bool).offset(i as isize) = true;
                }
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut current.base);
        }
    }

    #[inline]
    pub unsafe fn found(this: *const Self, index: i32) -> bool {
        *(&raw const (*this).found as *const bool).offset(index as isize)
    }

    #[inline]
    pub unsafe fn base_address(this: *const Self, index: i32) -> usize { Self::the_object(this, index).address() }

    #[inline]
    pub unsafe fn tagged_address(this: *const Self, index: i32) -> usize { Self::the_object(this, index).base.ptr() }

    #[inline]
    pub unsafe fn inner_address(this: *const Self, index: i32) -> usize {
        let offset: i32 =
            1i32.wrapping_add(RandomNumberGenerator::next_int_with_max((*this).rng, Self::MAX_INNER_POINTER_OFFSET));
        Self::base_address(this, index).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn compr_address(this: *const Self, index: i32) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::compress_any(Self::base_address(this, index))
    }

    #[inline]
    pub unsafe fn compr_inner(this: *const Self, index: i32) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::compress_any(Self::inner_address(this, index))
    }

    pub const SIZE: i32 = 256;

    pub const MAX_INNER_POINTER_OFFSET: i32 = 17 * TAGGED_SIZE;

    #[inline]
    pub unsafe fn the_object(this: *const Self, index: i32) -> TaggedHeapObject {
        *(&raw const (*this).the_object as *const TaggedHeapObject).offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocate_regular_object(this: *mut Self, isolate: *mut Isolate, size: u32) -> Tagged<FixedArray> {
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            AllocationType::Old,
            AllocationHint::new(),
        )
        .deref()
    }

    #[inline]
    pub unsafe fn allocate_code_object(this: *mut Self, isolate: *mut Isolate, size: u32) -> Tagged<InstructionStream> {
        rt::object!(
            assm = Assembler::construct_zone(
                &<variant_2<*mut Zone, *mut AccountingAllocator>>::new(Isolate::allocator(isolate)),
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                UniquePtrAssemblerBuffer::new()
            )
        );
        for _ in 0..size {
            Assembler::nop(assm); // supported on all architectures
        }
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(assm, isolate, &raw mut desc);
        let code: Tagged<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            CodeBuilder::build(t).deref()
        };
        Code::instruction_stream(code.arrow())
    }

    #[inline]
    pub unsafe fn allocate_trusted_object(
        this: *mut Self,
        isolate: *mut Isolate,
        size: u32,
    ) -> Tagged<TrustedFixedArray> {
        FactoryBase::<Factory>::new_trusted_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            AllocationType::Trusted,
        )
        .deref()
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
    type_info: std::ptr::null(),
    slots: RecordingVisitorVtable {
        destroy: RecordingVisitor::destroy,
        delete: |p0| unsafe {
            RecordingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RecordingVisitor::visit_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestDirectBasePointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)));
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::base_address(recorder.arrow(), REGULAR_OBJECT));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::base_address(recorder.arrow(), CODE_OBJECT));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::base_address(recorder.arrow(), TRUSTED_OBJECT));
        let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
        Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const regular_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const code_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const trusted_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestDirectBasePointerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DirectBasePointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 132);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 132), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 132), UniquePtrConservativeStackVisitorTestDirectBasePointerTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestDirectBasePointerTest>>(TestFactoryImplVtable::<ConservativeStackVisitorTestDirectBasePointerTest>::new_conservative_stack_visitor_test_direct_base_pointer_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestDirectBasePointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_DIRECT_BASE_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // In the following, we avoid negative tests, i.e., tests checking that objects
        // are not visited when there are no pointers to them on the stack. Such tests
        // are generally fragile and could fail on some platforms because of unforeseen
        // compiler optimizations. In general we cannot ensure in a portable way that
        // no pointer remained on the stack (or in some register) after the
        // initialization of RecordingVisitor and until the invocation of
        // Stack::IteratePointers.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestDirectBasePointerTestVtable {
        destroy: ConservativeStackVisitorTestDirectBasePointerTest::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestDirectBasePointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestDirectBasePointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestTaggedBasePointerTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestTaggedBasePointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::tagged_address(recorder.arrow(), REGULAR_OBJECT));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::tagged_address(recorder.arrow(), CODE_OBJECT));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::tagged_address(recorder.arrow(), TRUSTED_OBJECT));
        let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
        Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const regular_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const code_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const trusted_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_tagged_base_pointer_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestTaggedBasePointerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"TaggedBasePointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 161);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 161), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 161), UniquePtrConservativeStackVisitorTestTaggedBasePointerTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestTaggedBasePointerTest>>(TestFactoryImplVtable::<ConservativeStackVisitorTestTaggedBasePointerTest>::new_conservative_stack_visitor_test_tagged_base_pointer_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestTaggedBasePointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_TAGGED_BASE_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestTaggedBasePointerTestVtable {
        destroy: ConservativeStackVisitorTestTaggedBasePointerTest::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestTaggedBasePointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestTaggedBasePointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerPointerTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestInnerPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::inner_address(recorder.arrow(), REGULAR_OBJECT));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::inner_address(recorder.arrow(), CODE_OBJECT));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::inner_address(recorder.arrow(), TRUSTED_OBJECT));
        let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
        Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const regular_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const code_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const trusted_ptr,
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
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_pointer_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestInnerPointerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"InnerPointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 189);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 189), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 189), UniquePtrConservativeStackVisitorTestInnerPointerTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestInnerPointerTest>>(TestFactoryImplVtable::<ConservativeStackVisitorTestInnerPointerTest>::new_conservative_stack_visitor_test_inner_pointer_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestInnerPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_INNER_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestInnerPointerTestVtable {
        destroy: ConservativeStackVisitorTestInnerPointerTest::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestInnerPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestInnerPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestHalfWord1Test {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestHalfWord1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [RecordingVisitor::compr_address(recorder.arrow(), REGULAR_OBJECT), 0],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(&raw mut code_ptr, [RecordingVisitor::compr_address(recorder.arrow(), CODE_OBJECT), 0]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [RecordingVisitor::compr_address(recorder.arrow(), TRUSTED_OBJECT), 0],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
            Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[0]".as_ptr(),
                    &0,
                    &raw const regular_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            238,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[0]".as_ptr(),
                    &0,
                    &raw const code_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[0]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        246,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_half_word1_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestHalfWord1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"HalfWord1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 219);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 219), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 219), UniquePtrConservativeStackVisitorTestHalfWord1Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestHalfWord1Test>>(TestFactoryImplVtable::<ConservativeStackVisitorTestHalfWord1Test>::new_conservative_stack_visitor_test_half_word1_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestHalfWord1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestHalfWord1TestVtable {
        destroy: ConservativeStackVisitorTestHalfWord1Test::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestHalfWord1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestHalfWord1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestHalfWord2Test {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestHalfWord2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.arrow(), REGULAR_OBJECT)],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut code_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.arrow(), CODE_OBJECT)],
            );
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.arrow(), TRUSTED_OBJECT)],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
            Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[1]".as_ptr(),
                    &0,
                    &raw const regular_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            268,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[1]".as_ptr(),
                    &0,
                    &raw const code_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            269,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[1]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            270,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        275,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_half_word2_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestHalfWord2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"HalfWord2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 249);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 249), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 249), UniquePtrConservativeStackVisitorTestHalfWord2Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestHalfWord2Test>>(TestFactoryImplVtable::<ConservativeStackVisitorTestHalfWord2Test>::new_conservative_stack_visitor_test_half_word2_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestHalfWord2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_HALF_WORD2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestHalfWord2TestVtable {
        destroy: ConservativeStackVisitorTestHalfWord2Test::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestHalfWord2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestHalfWord2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerHalfWord1Test {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestInnerHalfWord1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [RecordingVisitor::compr_inner(recorder.arrow(), REGULAR_OBJECT), 0],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(&raw mut code_ptr, [RecordingVisitor::compr_inner(recorder.arrow(), CODE_OBJECT), 0]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [RecordingVisitor::compr_inner(recorder.arrow(), TRUSTED_OBJECT), 0],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
            Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[0]".as_ptr(),
                    &0,
                    &raw const regular_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            298,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[0]".as_ptr(),
                    &0,
                    &raw const code_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            299,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[0]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[0],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            300,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        306,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_half_word1_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestInnerHalfWord1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"InnerHalfWord1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 279);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 279), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 279), UniquePtrConservativeStackVisitorTestInnerHalfWord1Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestInnerHalfWord1Test>>(TestFactoryImplVtable::<ConservativeStackVisitorTestInnerHalfWord1Test>::new_conservative_stack_visitor_test_inner_half_word1_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestInnerHalfWord1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestInnerHalfWord1TestVtable {
        destroy: ConservativeStackVisitorTestInnerHalfWord1Test::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestInnerHalfWord1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestInnerHalfWord1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTestInnerHalfWord2Test {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl ConservativeStackVisitorTestInnerHalfWord2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrRecordingVisitor,
            recorder =
                make_unique::<RecordingVisitor>(
                    RecordingVisitor::new(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                )
        );
        // Ensure the heap is iterable before CSS.
        rt::object!(safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE));
        Heap::make_heap_iterable(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), CompleteSweepingReason::Testing);
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [0u32, RecordingVisitor::compr_inner(recorder.arrow(), REGULAR_OBJECT)],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(&raw mut code_ptr, [0u32, RecordingVisitor::compr_inner(recorder.arrow(), CODE_OBJECT)]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [0u32, RecordingVisitor::compr_inner(recorder.arrow(), TRUSTED_OBJECT)],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), recorder.get() as *mut RootVisitor);
            Stack::iterate_pointers_for_testing(Heap::stack(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)), &raw mut stack_visitor.base.base);
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[1]".as_ptr(),
                    &0,
                    &raw const regular_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            328,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[1]".as_ptr(),
                    &0,
                    &raw const code_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            329,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32_2(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[1]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[1],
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
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            330,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        REGULAR_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        CODE_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        335,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecordingVisitor::found(
                        recorder.arrow(),
                        TRUSTED_OBJECT
                    )),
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
                            __data: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        336,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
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
    }
}

pub static CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_stack_visitor_test_inner_half_word2_test_test_info() {
    *CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeStackVisitorTestInnerHalfWord2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConservativeStackVisitorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"InnerHalfWord2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 309);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 309), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 309), UniquePtrConservativeStackVisitorTestInnerHalfWord2Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeStackVisitorTestInnerHalfWord2Test>>(TestFactoryImplVtable::<ConservativeStackVisitorTestInnerHalfWord2Test>::new_conservative_stack_visitor_test_inner_half_word2_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTestInnerHalfWord2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_STACK_VISITOR_TEST_INNER_HALF_WORD2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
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
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTestInnerHalfWord2TestVtable {
        destroy: ConservativeStackVisitorTestInnerHalfWord2Test::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorTestInnerHalfWord2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeStackVisitorTestInnerHalfWord2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

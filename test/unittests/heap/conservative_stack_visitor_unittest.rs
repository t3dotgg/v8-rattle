// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/conservative-stack-visitor-unittest.cc

use crate::include::v8_internal::kNullAddress_;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_a1b3_8a1b3, make_unique_T_712, unique_ptr_001f, unique_ptr_09ec, unique_ptr_22d9, unique_ptr_2f26,
    unique_ptr_967b, unique_ptr_AssemblerBuffer, unique_ptr_d272,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, GarbageCollector, allocation_type, kTaggedSize};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitor;
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, complete_sweeping_reason};
use crate::src::heap::safepoint::{SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4,
    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

/// clang-format off
pub type Enum = i32;
pub const kRegularObject: Enum = 0;
pub const kCodeObject: Enum = 1;
pub const kTrustedObject: Enum = 2;
pub const kNumberOfObjects: Enum = 3;

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor {
    pub base: RootVisitor,
    pub rng_: *mut RandomNumberGenerator,
    /// Some heap objects that we want to check if they are visited or not.
    pub the_object_: [Tagged_HeapObject; kNumberOfObjects as usize],
    /// Have the objects been found?
    pub found_: [bool; kNumberOfObjects as usize],
}
// The code object's size is `kObjectSize` bytes and the maximum offset for
// inner pointers should fall inside.
const _: () = assert!(RecordingVisitor::kMaxInnerPointerOffset < RecordingVisitor::kSize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor_vtable {
    pub destroy: unsafe fn(*mut RecordingVisitor),
    pub delete: unsafe fn(*mut RecordingVisitor),
    pub VisitRootPointers: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RecordingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RecordingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RecordingVisitor) -> GarbageCollector,
}

pub static RecordingVisitor_VTABLE: rt::Const<(rt::VTable<RecordingVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecordingVisitor_vtable {
        destroy: RecordingVisitor::dtor,
        delete: |p0| unsafe {
            RecordingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RecordingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl RecordingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline(never)]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            rng_: Isolate::random_number_generator(isolate),
            the_object_: {
                let mut v_1 = rt::room!([Tagged_HeapObject; 3]);
                rt::construct_array(&raw mut v_1 as *mut Tagged_HeapObject, rt::len(&raw const v_1), |e_2| {
                    *e_2 = Tagged_HeapObject::new()
                });
                v_1
            },
            found_: rt::room!([bool; 3]),
        };
        this.base.vptr = &raw const RecordingVisitor_VTABLE.0.0.slots as *const rt::Table;
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Allocate some regular object.
        this.the_object_[0] = Self::AllocateRegularObject(&raw mut this, isolate, Self::kSize as u32).base;
        // Allocate a code object.
        this.the_object_[1] = Self::AllocateCodeObject(&raw mut this, isolate, Self::kSize as u32).base;
        // Allocate a trusted object.
        this.the_object_[2] = Self::AllocateTrustedObject(&raw mut this, isolate, Self::kSize as u32).base;
        // Mark the objects as not found;
        for i in 0..kNumberOfObjects {
            *(&raw mut this.found_ as *mut bool).offset(i as isize) = false;
        }
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.op_ne(end.base) {
            for i in 0..kNumberOfObjects {
                if current.op_deref().base.ptr()
                    == (*(&raw mut (*this).the_object_ as *mut Tagged_HeapObject).offset(i as isize)).base.ptr()
                {
                    *(&raw mut (*this).found_ as *mut bool).offset(i as isize) = true;
                }
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut current.base);
        }
    }

    #[inline]
    pub unsafe fn found(this: *const Self, index: i32) -> bool {
        *(&raw const (*this).found_ as *const bool).offset(index as isize)
    }

    #[inline]
    pub unsafe fn base_address(this: *const Self, index: i32) -> usize { Self::the_object(this, index).address() }

    #[inline]
    pub unsafe fn tagged_address(this: *const Self, index: i32) -> usize { Self::the_object(this, index).base.ptr() }

    #[inline]
    pub unsafe fn inner_address(this: *const Self, index: i32) -> usize {
        let offset: i32 =
            1i32.wrapping_add(RandomNumberGenerator::NextInt_i32((*this).rng_, Self::kMaxInnerPointerOffset));
        Self::base_address(this, index).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn compr_address(this: *const Self, index: i32) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(Self::base_address(this, index))
    }

    #[inline]
    pub unsafe fn compr_inner(this: *const Self, index: i32) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(Self::inner_address(this, index))
    }

    pub const kSize: i32 = 256;

    pub const kMaxInnerPointerOffset: i32 = 17 * kTaggedSize;

    #[inline]
    pub unsafe fn the_object(this: *const Self, index: i32) -> Tagged_HeapObject {
        *(&raw const (*this).the_object_ as *const Tagged_HeapObject).offset(index as isize)
    }

    #[inline]
    pub unsafe fn AllocateRegularObject(
        this: *mut Self,
        isolate: *mut Isolate,
        size: u32,
    ) -> internal_Tagged_c3d49<FixedArray> {
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .internal_op_deref_const_a21ff()
    }

    #[inline]
    pub unsafe fn AllocateCodeObject(
        this: *mut Self,
        isolate: *mut Isolate,
        size: u32,
    ) -> internal_Tagged_c3d49<InstructionStream> {
        rt::local!(assm, Assembler);
        Assembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_ref(
            assm,
            &variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_7e8d7(Isolate::allocator(isolate)),
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _assm = rt::guard(assm);
        for _ in 0..size {
            Assembler::nop(assm); // supported on all architectures
        }
        let mut desc = CodeDesc::new();
        Assembler::GetCode(assm, isolate, &raw mut desc);
        let code: internal_Tagged_c3d49<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            Factory_CodeBuilder::Build(t_1).internal_op_deref_const_a21ff()
        };
        Code::instruction_stream(code.op_arrow())
    }

    #[inline]
    pub unsafe fn AllocateTrustedObject(
        this: *mut Self,
        isolate: *mut Isolate,
        size: u32,
    ) -> internal_Tagged_c3d49<TrustedFixedArray> {
        FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            allocation_type::kTrusted,
        )
        .internal_op_deref_const_a21ff()
    }
}

// In the following, we avoid negative tests, i.e., tests checking that objects
// are not visited when there are no pointers to them on the stack. Such tests
// are generally fragile and could fail on some platforms because of unforeseen
// compiler optimizations. In general we cannot ensure in a portable way that
// no pointer remained on the stack (or in some register) after the
// initialization of RecordingVisitor and until the invocation of
// Stack::IteratePointers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_DirectBasePointer_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_DirectBasePointer_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test),
    pub Setup:
        unsafe fn(*mut ConservativeStackVisitorTest_DirectBasePointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_DirectBasePointer_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_DirectBasePointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_DirectBasePointer_Test_vtable {
        destroy: ConservativeStackVisitorTest_DirectBasePointer_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_DirectBasePointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_DirectBasePointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_DirectBasePointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_DirectBasePointer_Test_VTABLE.0.0.slots as *const rt::Table;
        // In the following, we avoid negative tests, i.e., tests checking that objects
        // are not visited when there are no pointers to them on the stack. Such tests
        // are generally fragile and could fail on some platforms because of unforeseen
        // compiler optimizations. In general we cannot ensure in a portable way that
        // no pointer remained on the stack (or in some register) after the
        // initialization of RecordingVisitor and until the invocation of
        // Stack::IteratePointers.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::base_address(recorder.op_arrow(), kRegularObject));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::base_address(recorder.op_arrow(), kCodeObject));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::base_address(recorder.op_arrow(), kTrustedObject));
        let mut stack_visitor = ConservativeStackVisitor::new(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            recorder.get() as *mut RootVisitor,
        );
        Stack::IteratePointersForTesting(
            Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
            &raw mut stack_visitor.base.base,
        );
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const regular_ptr,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const code_ptr,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const trusted_ptr,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_DirectBasePointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_DirectBasePointer_Test_test_info_() {
    *ConservativeStackVisitorTest_DirectBasePointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"DirectBasePointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 132);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 132), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 132), unique_ptr_22d9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_DirectBasePointer_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_DirectBasePointer_Test>::internal_new_4fb5b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_DirectBasePointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_TaggedBasePointer_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_TaggedBasePointer_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test),
    pub Setup:
        unsafe fn(*mut ConservativeStackVisitorTest_TaggedBasePointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_TaggedBasePointer_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_TaggedBasePointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_TaggedBasePointer_Test_vtable {
        destroy: ConservativeStackVisitorTest_TaggedBasePointer_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_TaggedBasePointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_TaggedBasePointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_TaggedBasePointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_TaggedBasePointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::tagged_address(recorder.op_arrow(), kRegularObject));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::tagged_address(recorder.op_arrow(), kCodeObject));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::tagged_address(recorder.op_arrow(), kTrustedObject));
        let mut stack_visitor = ConservativeStackVisitor::new(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            recorder.get() as *mut RootVisitor,
        );
        Stack::IteratePointersForTesting(
            Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
            &raw mut stack_visitor.base.base,
        );
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const regular_ptr,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const code_ptr,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const trusted_ptr,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_TaggedBasePointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_TaggedBasePointer_Test_test_info_() {
    *ConservativeStackVisitorTest_TaggedBasePointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_967b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TaggedBasePointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 161);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 161), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 161), unique_ptr_967b::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_TaggedBasePointer_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_TaggedBasePointer_Test>::internal_new_a0eb8());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_TaggedBasePointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerPointer_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerPointer_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test),
    pub Setup:
        unsafe fn(*mut ConservativeStackVisitorTest_InnerPointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_InnerPointer_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_InnerPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_InnerPointer_Test_vtable {
        destroy: ConservativeStackVisitorTest_InnerPointer_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_InnerPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_InnerPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_InnerPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_InnerPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        let mut regular_ptr: usize = 0;
        rt::store_volatile(&raw mut regular_ptr, RecordingVisitor::inner_address(recorder.op_arrow(), kRegularObject));
        let mut code_ptr: usize = 0;
        rt::store_volatile(&raw mut code_ptr, RecordingVisitor::inner_address(recorder.op_arrow(), kCodeObject));
        let mut trusted_ptr: usize = 0;
        rt::store_volatile(&raw mut trusted_ptr, RecordingVisitor::inner_address(recorder.op_arrow(), kTrustedObject));
        let mut stack_visitor = ConservativeStackVisitor::new(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            recorder.get() as *mut RootVisitor,
        );
        Stack::IteratePointersForTesting(
            Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
            &raw mut stack_visitor.base.base,
        );
        // Make sure to keep the pointers alive.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"regular_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const regular_ptr,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"code_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const code_ptr,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"trusted_ptr".as_ptr(),
                kNullAddress_.p(),
                &raw const trusted_ptr,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_InnerPointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_InnerPointer_Test_test_info_() {
    *ConservativeStackVisitorTest_InnerPointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"InnerPointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 189);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 189), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 189), unique_ptr_09ec::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_InnerPointer_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_InnerPointer_Test>::internal_new_c17c0());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_InnerPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_HalfWord1_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_HalfWord1_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test),
    pub Setup: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_HalfWord1_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_HalfWord1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_HalfWord1_Test_vtable {
        destroy: ConservativeStackVisitorTest_HalfWord1_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_HalfWord1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_HalfWord1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_HalfWord1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_HalfWord1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [RecordingVisitor::compr_address(recorder.op_arrow(), kRegularObject), 0],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut code_ptr,
                [RecordingVisitor::compr_address(recorder.op_arrow(), kCodeObject), 0],
            );
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [RecordingVisitor::compr_address(recorder.op_arrow(), kTrustedObject), 0],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), recorder.get() as *mut RootVisitor);
            Stack::IteratePointersForTesting(
                Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut stack_visitor.base.base,
            );
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[0]".as_ptr(),
                    &0,
                    &raw const regular_ptr[0],
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            238,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[0]".as_ptr(),
                    &0,
                    &raw const code_ptr[0],
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[0]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[0],
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        246,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_HalfWord1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_HalfWord1_Test_test_info_() {
    *ConservativeStackVisitorTest_HalfWord1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_001f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"HalfWord1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 219);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 219), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 219), unique_ptr_001f::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_HalfWord1_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_HalfWord1_Test>::internal_new_f1b5b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_HalfWord1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_HalfWord2_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_HalfWord2_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test),
    pub Setup: unsafe fn(*mut ConservativeStackVisitorTest_HalfWord2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_HalfWord2_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_HalfWord2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_HalfWord2_Test_vtable {
        destroy: ConservativeStackVisitorTest_HalfWord2_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_HalfWord2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_HalfWord2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_HalfWord2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_HalfWord2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.op_arrow(), kRegularObject)],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut code_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.op_arrow(), kCodeObject)],
            );
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [0u32, RecordingVisitor::compr_address(recorder.op_arrow(), kTrustedObject)],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), recorder.get() as *mut RootVisitor);
            Stack::IteratePointersForTesting(
                Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut stack_visitor.base.base,
            );
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[1]".as_ptr(),
                    &0,
                    &raw const regular_ptr[1],
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            268,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[1]".as_ptr(),
                    &0,
                    &raw const code_ptr[1],
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            269,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[1]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[1],
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            270,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        275,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_HalfWord2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_HalfWord2_Test_test_info_() {
    *ConservativeStackVisitorTest_HalfWord2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a1b3_8a1b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"HalfWord2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 249);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 249), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 249), __Cr_unique_ptr_a1b3_8a1b3::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_HalfWord2_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_HalfWord2_Test>::internal_new_2279b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_HalfWord2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerHalfWord1_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerHalfWord1_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test),
    pub Setup:
        unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_InnerHalfWord1_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_InnerHalfWord1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_InnerHalfWord1_Test_vtable {
        destroy: ConservativeStackVisitorTest_InnerHalfWord1_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_InnerHalfWord1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_InnerHalfWord1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_InnerHalfWord1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_InnerHalfWord1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [RecordingVisitor::compr_inner(recorder.op_arrow(), kRegularObject), 0],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(&raw mut code_ptr, [RecordingVisitor::compr_inner(recorder.op_arrow(), kCodeObject), 0]);
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [RecordingVisitor::compr_inner(recorder.op_arrow(), kTrustedObject), 0],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), recorder.get() as *mut RootVisitor);
            Stack::IteratePointersForTesting(
                Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut stack_visitor.base.base,
            );
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[0]".as_ptr(),
                    &0,
                    &raw const regular_ptr[0],
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            298,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[0]".as_ptr(),
                    &0,
                    &raw const code_ptr[0],
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            299,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[0]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[0],
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            300,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        306,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_InnerHalfWord1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_InnerHalfWord1_Test_test_info_() {
    *ConservativeStackVisitorTest_InnerHalfWord1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f26);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"InnerHalfWord1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 279);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 279), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 279), unique_ptr_2f26::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_InnerHalfWord1_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_InnerHalfWord1_Test>::internal_new_8e2e3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_InnerHalfWord1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerHalfWord2_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorTest_InnerHalfWord2_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test),
    pub delete: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test),
    pub SetUp: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test),
    pub TearDown: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test),
    pub TestBody: unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test),
    pub Setup:
        unsafe fn(*mut ConservativeStackVisitorTest_InnerHalfWord2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeStackVisitorTest_InnerHalfWord2_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorTest_InnerHalfWord2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorTest_InnerHalfWord2_Test_vtable {
        destroy: ConservativeStackVisitorTest_InnerHalfWord2_Test::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorTest_InnerHalfWord2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeStackVisitorTest_InnerHalfWord2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeStackVisitorTest_InnerHalfWord2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeStackVisitorTest_InnerHalfWord2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut recorder = make_unique_T_712::<RecordingVisitor>(RecordingVisitor::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        )));
        let _recorder = rt::guard(&raw mut recorder);
        // Ensure the heap is iterable before CSS.
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            safepoint_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(safepoint_scope);
        Heap::MakeHeapIterable(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            complete_sweeping_reason::kTesting,
        );
        {
            let mut regular_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut regular_ptr,
                [0u32, RecordingVisitor::compr_inner(recorder.op_arrow(), kRegularObject)],
            );
            let mut code_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut code_ptr,
                [0u32, RecordingVisitor::compr_inner(recorder.op_arrow(), kCodeObject)],
            );
            let mut trusted_ptr: [u32; 2] = [0; 2];
            rt::store_volatile(
                &raw mut trusted_ptr,
                [0u32, RecordingVisitor::compr_inner(recorder.op_arrow(), kTrustedObject)],
            );
            let mut stack_visitor = ConservativeStackVisitor::new(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), recorder.get() as *mut RootVisitor);
            Stack::IteratePointersForTesting(
                Heap::stack(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut stack_visitor.base.base,
            );
            // Make sure to keep the pointers alive.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"regular_ptr[1]".as_ptr(),
                    &0,
                    &raw const regular_ptr[1],
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            328,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"code_ptr[1]".as_ptr(),
                    &0,
                    &raw const code_ptr[1],
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            329,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
                    &raw mut gtest_ar,
                    c"static_cast<uint32_t>(0)".as_ptr(),
                    c"trusted_ptr[1]".as_ptr(),
                    &0,
                    &raw const trusted_ptr[1],
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            330,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // The objects should have been visited.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kRegularObject,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kRegularObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kCodeObject,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        335,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kCodeObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecordingVisitor::found(
                    recorder.op_arrow(),
                    kTrustedObject,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        336,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder->found(kTrustedObject)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static ConservativeStackVisitorTest_InnerHalfWord2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConservativeStackVisitorTest_InnerHalfWord2_Test_test_info_() {
    *ConservativeStackVisitorTest_InnerHalfWord2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d272);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConservativeStackVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"InnerHalfWord2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 309);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 309), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/conservative-stack-visitor-unittest.cc".as_ptr(), 309), unique_ptr_d272::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConservativeStackVisitorTest_InnerHalfWord2_Test>>(TestFactoryImpl::<ConservativeStackVisitorTest_InnerHalfWord2_Test>::internal_new_be926());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ConservativeStackVisitorTest_InnerHalfWord2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

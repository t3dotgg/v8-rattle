// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_value::Value;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::map::{MapIteratorAssessment, eq, ne};
use crate::lib::memory::{allocator, eq_value, shared_ptr};
use crate::lib::ostream::{print_str, print_string_view};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::vector::{eq_2, vector};
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CheckMessageStream, cmp_ne_impl_i32};
use crate::src::base::region_allocator::RegionAllocatorRegion;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::vector::Vector;
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::common::globals::{AllocationSpace, BinaryOperationFeedbackType, HeapObjectReferenceType, PtrComprCageBase};
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::node::Node;
use crate::src::copies::base::logging::{cmp_ge_impl_u32, cmp_le_impl_i32_u16};
use crate::src::flags::flags::FlagValue;
use crate::src::flags::flags_impl::Flag;
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::print_object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
    TaggedUnionSwissNameDictionary, TaggedWeak, Weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Number, Union};
use crate::src::snapshot::code_serializer::SourceHash;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{CanonicalTypeIndex, HeapType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::shared::copies::src::base::logging;
use crate::test_::unittests::base::logging_unittest::{
    TestClass1, TestClass2, TestEnum1, TestEnum2, TestEnum3, TestEnum4, TestEnum5, TestEnum6, TestEnum7, TestEnum8,
};
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState;
use crate::test_::unittests::sandbox::pointer_table_unittest::DummyAddress;
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::WasmValWrapper;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_to_string(ret: Ptr<string>, ts: Ptr<TaggedSmi>) {
    rt::object!(oss = CheckMessageStream::construct());
    print_object(oss.cast(), TaggedObject::from_tagged_impl(ts.base));
    oss.cast::<ostringstream>().str(ret);
}

/// Define PrintCheckOperand<T> for each T which defines operator<< for ostream,
/// except types explicitly specialized below.
pub unsafe fn print_check_operand(ret: Ptr<string>, mut val: TaggedSmi) { print_to_string(ret, val.p()); }

/// Build the error message string.  This is separate from the "Impl"
/// function template because it is not performance critical and so can
/// be out of line, while the "Impl" code should be inline. Caller
/// takes ownership of the returned string.
#[inline(never)]
pub unsafe fn make_check_op_string(lhs: Ptr<TaggedSmi>, rhs: Ptr<TaggedSmi>, msg: Ptr<i8>) -> Ptr<string> {
    let lhs_is_printable = true;
    let rhs_is_printable = true;
    rt::object!(ss = CheckMessageStream::construct());
    print_str(ss.cast(), msg);
    {
        rt::scoped!(string, tmp_lhs_str = string::new());
        rt::scoped!(string, tmp_rhs_str = string::new());
        {
            rt::object!(string, t = print_check_operand(*lhs));
            tmp_lhs_str.assign_move(t);
        }
        {
            rt::object!(string, t = print_check_operand(*rhs));
            tmp_rhs_str.assign_move(t);
        }
        let lhs_str: string_view =
            if lhs_is_printable { tmp_lhs_str.to_basic_string_view() } else { string_view::of(c"<unprintable>") };
        let rhs_str: string_view =
            if rhs_is_printable { tmp_rhs_str.to_basic_string_view() } else { string_view::of(c"<unprintable>") };
        let max_inline_length: usize = 50;
        if lhs_str.size().max(rhs_str.size()) <= max_inline_length {
            print_str(
                print_string_view(
                    print_str(print_string_view(print_str(ss.cast(), c" (".p()), lhs_str), c" vs. ".p()),
                    rhs_str,
                ),
                c")".p(),
            );
        } else {
            print_str(
                print_string_view(
                    print_str(print_string_view(print_str(ss.cast(), c"\n   ".p()), lhs_str), c"\n vs.\n   ".p()),
                    rhs_str,
                ),
                c"\n".p(),
            );
        }
    }
    let p = rt::operator_new(size_of::<string>()).cast::<string>();
    ss.cast::<ostringstream>().str(p);
    p
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_instruction_operand(lhs: MapIteratorAssessment, rhs: MapIteratorAssessment) -> bool {
    eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_2(lhs: Ptr<string>, rhs: Ptr<i8>) -> bool { eq_str(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(lhs: string_view, rhs: Ptr<string>) -> bool {
    crate::lib::string_view::eq(lhs, rhs.to_basic_string_view())
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_2(lhs: Ptr<vector<u8, allocator<u8>>>, rhs: Ptr<vector<u8, allocator<u8>>>) -> bool {
    crate::lib::vector::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_value(lhs: Ptr<Local<Value>>, rhs: Ptr<Local<Value>>) -> bool { (*lhs).eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_maybe(lhs: Ptr<Maybe<i32>>, rhs: Ptr<Maybe<i32>>) -> bool { (*lhs).eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_threaded_list_base_iterator(
    lhs: ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
    rhs: ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_entry_value(lhs: Vector<EntryValue>, rhs: Vector<EntryValue>) -> bool {
    lhs.eq_entry_value(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8(lhs: Vector<u8>, rhs: Vector<u8>) -> bool { lhs.eq_vector(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_class1_test_class1(lhs: TestClass1, rhs: TestClass1) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_class1_test_class2(lhs: TestClass2, rhs: TestClass1) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_cpp_gc_managed_ptr(
    lhs: Ptr<CppGCManagedPtr<NativeModule>>,
    rhs: CppGCManagedPtr<NativeModule>,
) -> bool {
    (*lhs).eq_cpp_gc_managed_ptr(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: Ptr<DummyAddress>, rhs: usize) -> bool { lhs.to_usize() == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_feedback_slot(lhs: FeedbackSlot, rhs: FeedbackSlot) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_bool(lhs: FlagValue<bool>, rhs: bool) -> bool { lhs.to_value() == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: FlagValue<i32>, rhs: i32) -> bool { lhs.to_value() == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_float32(lhs: Float32, rhs: Float32) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_details(lhs: PropertyDetails, rhs: PropertyDetails) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_compr_cage_base(lhs: PtrComprCageBase, rhs: PtrComprCageBase) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_source_hash(lhs: Ptr<SourceHash>, rhs: Ptr<SourceHash>) -> bool { (*lhs).eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object_heap_object(lhs: TaggedHeapObject, rhs: TaggedHeapObject) -> bool {
    lhs.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_heap_object(lhs: TaggedHeapObject, rhs: TaggedObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_undefined(
    lhs: TaggedHeapObject,
    rhs: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
) -> bool {
    lhs.base.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object_object(lhs: TaggedObject, rhs: TaggedHeapObject) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_the_hole(lhs: TaggedObject, rhs: TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>>) -> bool {
    lhs.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_fixed_array(
    lhs: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>,
    rhs: TaggedUnionSwissNameDictionary,
) -> bool {
    lhs.base.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_undefined(
    lhs: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
    rhs: TaggedObject,
) -> bool {
    lhs.base.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_smi(lhs: TaggedSmi, rhs: TaggedUnionSwissNameDictionary) -> bool { lhs.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_rpo_number(lhs: RpoNumber, rhs: RpoNumber) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_interpreter_state(lhs: Ptr<InterpreterState>, rhs: Ptr<InterpreterState>) -> bool {
    (*lhs).eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_bytecode_node(lhs: Ptr<BytecodeNode>, rhs: Ptr<BytecodeNode>) -> bool { (*lhs).eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_wasm_val_wrapper(lhs: Ptr<WasmValWrapper>, rhs: Ptr<WasmValWrapper>) -> bool {
    (*lhs).eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_canonical_type_index(lhs: CanonicalTypeIndex, rhs: CanonicalTypeIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_type(lhs: HeapType, rhs: HeapType) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_wasm_detected_features(lhs: WasmDetectedFeatures, rhs: WasmDetectedFeatures) -> bool {
    lhs.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64(lhs: f64, rhs: FlagValue<f64>) -> bool { lhs == rhs.to_value() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_flag_value(lhs: i32, rhs: FlagValue<i32>) -> bool { lhs == rhs.to_value() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_str(lhs: Ptr<rt::c_void>, rhs: FlagValue<Ptr<i8>>) -> bool { rhs.to_value().is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_flag(lhs: Ptr<rt::c_void>, rhs: Ptr<Flag>) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32_atomic(lhs: u32, rhs: Ptr<atomic<u32, __atomic_base<u32>>>) -> bool {
    lhs == rhs.to_value()
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32_flag_value(lhs: u32, rhs: FlagValue<u32>) -> bool { lhs == rhs.to_value() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum1(lhs: TestEnum1, rhs: TestEnum1) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum3(lhs: TestEnum3, rhs: TestEnum3) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum5(lhs: TestEnum5, rhs: TestEnum5) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum7(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_allocation_space(lhs: AllocationSpace, rhs: AllocationSpace) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_number(lhs: Ptr<Node>, rhs: TNode<Number>) -> bool { lhs == rhs.to_node_ptr() }

#[inline(always)]
pub unsafe fn cmp_ne_impl_instruction_operand(lhs: MapIteratorAssessment, rhs: MapIteratorAssessment) -> bool {
    ne(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_region_allocator_region(
    lhs: __tree_const_iterator<
        Ptr<RegionAllocatorRegion>,
        Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
    >,
    rhs: __tree_const_iterator<
        Ptr<RegionAllocatorRegion>,
        Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
    >,
) -> bool {
    ne_tree_const_iterator(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_wasm_wrapper_handle(
    lhs: shared_ptr<WasmWrapperHandle>,
    rhs: shared_ptr<WasmWrapperHandle>,
) -> bool {
    !eq_value(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_class1_vector(
    lhs: Ptr<vector<TestClass1, allocator<TestClass1>>>,
    rhs: Ptr<vector<TestClass1, allocator<TestClass1>>>,
) -> bool {
    !eq_2(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_thread_id(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.ne(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_class1(lhs: TestClass1, rhs: TestClass1) -> bool { !lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_source_hash(lhs: Ptr<SourceHash>, rhs: Ptr<SourceHash>) -> bool { (*lhs).ne(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_int32_t(lhs: TNode<Int32T>, rhs: TNode<Int32T>) -> bool {
    lhs.to_node_ptr() != rhs.to_node_ptr()
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_heap_object(lhs: TaggedHeapObject, rhs: TaggedHeapObject) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_js_array_buffer(
    lhs: Tagged<JSArrayBuffer>,
    rhs: TaggedUnion<Union<JSArrayBuffer, Undefined>>,
) -> bool {
    lhs.base.base.ne(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_object_heap_object(lhs: TaggedObject, rhs: TaggedHeapObject) -> bool { lhs.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_object_object(lhs: TaggedObject, rhs: TaggedObject) -> bool { lhs.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_smi(lhs: TaggedSmi, rhs: TaggedSmi) -> bool { lhs.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_shared_function_info(
    lhs: TaggedWeak<Weak<SharedFunctionInfo>>,
    rhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    lhs.ne(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_bytecode_node(lhs: Ptr<BytecodeNode>, rhs: Ptr<BytecodeNode>) -> bool { (*lhs).ne(rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_allocation_space(lhs: AllocationSpace, rhs: AllocationSpace) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
    rhs: Option<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: TestClass2, rhs: TestClass2) -> bool { lhs.lt(rhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum4(lhs: TestEnum4, rhs: TestEnum4) -> bool { lhs as u8 >= rhs as u8 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum6(lhs: TestEnum6, rhs: TestEnum6) -> bool { lhs as i32 >= rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_ge_impl_test_enum8(lhs: TestEnum8, rhs: TestEnum8) -> bool { lhs as i8 >= rhs as i8 }

#[inline(always)]
pub unsafe fn cmp_gt_impl(lhs: TestEnum7, rhs: TestEnum7) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_enum2(lhs: i32, rhs: TestEnum2) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_binary_operation_feedback_type(lhs: i32, rhs: BinaryOperationFeedbackType) -> bool {
    lhs >= 0 && lhs as u32 == rhs as u32
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_field(lhs: i32, rhs: ContextField) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_isize(lhs: isize, rhs: u8) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_2(lhs: isize, rhs: usize) -> bool { lhs >= 0 && lhs as usize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_i16(lhs: i16, rhs: u8) -> bool { lhs >= 0 && lhs as u16 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16(lhs: i16, rhs: u16) -> bool { lhs >= 0 && lhs as u16 == rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_i32(lhs: i32, rhs: u8) -> bool { lhs < 0 || (lhs as u32) < rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_i8(lhs: i8, rhs: u32) -> bool { lhs < 0 || (lhs as u8 as u32) < rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: isize, rhs: u8) -> bool { lhs <= 0 || lhs as usize <= rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_3(lhs: u8, rhs: i32) -> bool { logging::cmp_eq_impl_i32(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_test_enum2(lhs: TestEnum2, rhs: i32) -> bool { cmp_ne_impl_i32(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_u16(lhs: u16, rhs: i32) -> bool { cmp_le_impl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn check_eq_impl_f64(lhs: f64, rhs: f64, msg: Ptr<i8>) -> Ptr<string> {
    let cmp = lhs == rhs;
    if cmp { Ptr::null() } else { crate::src::base::logging::make_check_op_string(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_eq_impl_i32(lhs: i32, rhs: u32, msg: Ptr<i8>) -> Ptr<string> {
    let cmp = crate::src::base::logging::cmp_eq_impl_i32(lhs, rhs);
    if cmp { Ptr::null() } else { crate::src::base::logging::make_check_op_string(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_eq_impl_smi(lhs: TaggedSmi, rhs: TaggedSmi, msg: Ptr<i8>) -> Ptr<string> {
    let cmp = logging::cmp_eq_impl_smi_smi(lhs, rhs);
    if cmp { Ptr::null() } else { make_check_op_string(lhs.p(), rhs.p(), msg) }
}

#[inline(always)]
pub unsafe fn check_ge_impl(lhs: u32, rhs: i32, msg: Ptr<i8>) -> Ptr<string> {
    let cmp = cmp_ge_impl_u32(lhs, rhs);
    if cmp { Ptr::null() } else { crate::src::base::logging::make_check_op_string(lhs, rhs, msg) }
}

#[inline(always)]
pub unsafe fn check_gt_impl(lhs: i32, rhs: i32, msg: Ptr<i8>) -> Ptr<string> {
    let cmp = lhs > rhs;
    if cmp { Ptr::null() } else { crate::src::base::logging::make_check_op_string(lhs, rhs, msg) }
}

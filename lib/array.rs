// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::experimental::fuzztests::modules_fuzztest::Construct;
use crate::experimental::redline::fast::scope;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::vector;
use crate::lib::algorithm::{equal_str, fill_n};
use crate::lib::iterator::__wrap_iter;
use crate::lib::optional::optional;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequenceUsize, __empty, integer_sequence_2, integer_sequence_3, pair,
};
use crate::src::base::small_vector;
use crate::src::base::small_vector::Index;
use crate::src::handles::handles::DirectHandle;
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMemberGCedWithDestructor;
#[cfg(feature = "unittests")]
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderPublishTrackingInterface;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::CompareEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::EphemeronPair;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::JSEntryStub;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::LifetimePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMapFocusedTree;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::lib::array::{__to_array_rvalue_impl_2, __to_array_rvalue_impl_3, __to_array_rvalue_impl_5};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::IntegerSequenceUsize1;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::objects::objects;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::CharacterRange;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::{
    WasmFullDecoderAssembler, WasmFullDecoderConstantExpressionInterface, WasmFullDecoderEmptyInterface,
    WasmFullDecoderLiftoffCompiler, WasmFullDecoderTurboshaftGraphBuildingInterface,
};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::StandardType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::SmallZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array<_Tp, const SIZE: usize> {
    pub __elems: [_Tp; SIZE],
}

#[cfg(feature = "v8")]
pub type ArrayFocusedTree = array<*const PersistentMapFocusedTree<*mut Node, CsaLoadEliminationFieldInfo>, 32>;

#[cfg(feature = "v8")]
pub type ArrayFocusedTree_2 = array<*const PersistentMapFocusedTree<*mut Node, FieldOrElementValue>, 32>;

#[cfg(feature = "v8")]
pub type ArrayFocusedTree_3 = array<*const PersistentMapFocusedTree<Variable, *mut Node>, 32>;

#[cfg(feature = "unittests")]
pub type ArrayEphemeronKey = array<EphemeronPair<EphemeronKey, EphemeronValue>, 3>;

impl<_Tp: Copy, const SIZE: usize> array<_Tp, SIZE> {
    #[inline]
    pub unsafe fn new_2() -> Self
    where
        _Tp: scope::New,
    {
        Self {
            __elems: {
                rt::local!(v, [_Tp; SIZE]);
                rt::construct_array(v as *mut _Tp, rt::len(v), |e_2| *e_2 = <_Tp as scope::New>::new());
                *v
            },
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        _Tp: scope::New,
    {
        rt::construct_array(&raw mut (*this).__elems as *mut _Tp, rt::len(&raw const (*this).__elems), |e_1| {
            *e_1 = <_Tp as scope::New>::new()
        });
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: rt::Destroy,
    {
        rt::destroy_array(&raw mut (*this).__elems as *mut _Tp, rt::len(&raw const (*this).__elems));
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _Tp: scope::New,
    {
        Self {
            __elems: {
                let mut v = rt::room::<[_Tp; SIZE]>();
                rt::construct_array(&raw mut v as *mut _Tp, rt::len(&raw const v), |e_2| {
                    *e_2 = <_Tp as scope::New>::new()
                });
                v
            },
        }
    }

    /// No explicit construct/copy/destroy for aggregate type
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const _Tp) {
        fill_n::<*mut _Tp, usize, _Tp>(Self::data(this), SIZE, __u);
    }

    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> { __wrap_iter::<*mut _Tp>::with_x(Self::data(this)) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::with_x(Self::data_const(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::with_x(Self::data(this).add(SIZE))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::with_x(Self::data_const(this).add(SIZE))
    }

    /// capacity:
    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize { SIZE }

    #[inline]
    pub unsafe fn size(self) -> usize { SIZE }

    /// element access:
    #[inline]
    pub unsafe fn index(this: *mut Self, __n: usize) -> *mut _Tp {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn index_const(this: *const Self, __n: usize) -> *const _Tp {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems as *const _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn at_const(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems as *const _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { &raw mut (*this).__elems as *mut _Tp }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const _Tp { &raw const (*this).__elems as *const _Tp }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type ArrayCompareEntry4096 = array<CompareEntry<u8>, 4096>;

#[cfg(feature = "unittests")]
pub type ArrayCompareEntry1024 = array<CompareEntry<u32>, 1024>;

#[cfg(feature = "unittests")]
pub type ArrayCompareEntry512 = array<CompareEntry<usize>, 512>;

#[cfg(feature = "unittests")]
pub type ArrayCompareEntry2048 = array<CompareEntry<u16>, 2048>;

#[cfg(feature = "v8")]
pub type ArrayFn = array<Option<unsafe fn(*mut WasmFullDecoderConstantExpressionInterface, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type ArrayFn_2 = array<Option<unsafe fn(*mut WasmFullDecoderEmptyInterface, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "unittests")]
pub type ArrayFn_3 = array<Option<unsafe fn(*mut WasmFullDecoderPublishTrackingInterface, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type ArrayFn_4 = array<Option<unsafe fn(*mut WasmFullDecoderAssembler, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type ArrayFn_5 = array<Option<unsafe fn(*mut WasmFullDecoderLiftoffCompiler, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type ArrayFn_6 =
    array<Option<unsafe fn(*mut WasmFullDecoderTurboshaftGraphBuildingInterface, WasmOpcode) -> i32>, 256>;

pub type ArrayBool = array<array<bool, 17>, 17>;

pub type ArrayI8 = array<array<i8, 16>, 100>;

pub type ArrayU8 = array<array<u8, 8>, 4>;

#[cfg(feature = "v8")]
pub type ArrayStandardType = array<array<StandardType, 17>, 17>;

pub type ArrayUnitValue = array<optional<u32>, 21>;

#[cfg(feature = "v8")]
pub type ArrayBuiltin = array<pair<Builtin, *mut JSEntryStub>, 3>;

#[cfg(feature = "v8")]
pub type ArrayMutablePage = array<pair<*mut MutablePage, usize>, 128>;

#[cfg(feature = "v8")]
pub type ArrayArchInstResource = array<pair<ArchInstResource, i8>, 6>;

pub type ArrayString2 = array<basic_string<i8>, 2>;

pub type ArrayString3 = array<basic_string<i8>, 3>;

pub type ArrayString4 = array<basic_string<i8>, 4>;

pub type ArrayString7 = array<basic_string<i8>, 7>;

pub type ArrayStringView12 = array<basic_string_view<i8, CharTraitsI8>, 12>;

pub type ArrayStringView1 = array<basic_string_view<i8, CharTraitsI8>, 1>;

pub type ArrayStringView20 = array<basic_string_view<i8, CharTraitsI8>, 20>;

pub type ArrayStringView21 = array<basic_string_view<i8, CharTraitsI8>, 21>;

pub type ArrayStringView2 = array<basic_string_view<i8, CharTraitsI8>, 2>;

pub type ArrayStringView3 = array<basic_string_view<i8, CharTraitsI8>, 3>;

pub type ArrayStringView4 = array<basic_string_view<i8, CharTraitsI8>, 4>;

pub type ArrayStringView5 = array<basic_string_view<i8, CharTraitsI8>, 5>;

pub type ArrayStringView6 = array<basic_string_view<i8, CharTraitsI8>, 6>;

pub type ArrayStringView7 = array<basic_string_view<i8, CharTraitsI8>, 7>;

pub type ArrayStringView9 = array<basic_string_view<i8, CharTraitsI8>, 9>;

#[cfg(feature = "cctest")]
pub type ArrayObjectGlobal = array<Global<Object>, 10>;

#[cfg(feature = "v8")]
pub type ArrayString = array<Local<String>, 1>;

#[cfg(feature = "cctest")]
pub type ArrayValue10 = array<Local<Value>, 10>;

#[cfg(feature = "v8")]
pub type ArrayValue1 = array<Local<Value>, 1>;

#[cfg(feature = "cctest")]
pub type ArrayValue2 = array<Local<Value>, 2>;

#[cfg(feature = "cctest")]
pub type ArrayValue3 = array<Local<Value>, 3>;

#[cfg(feature = "cctest")]
pub type ArrayValue4 = array<Local<Value>, 4>;

#[cfg(feature = "cctest")]
pub type ArrayValue6 = array<Local<Value>, 6>;

#[cfg(feature = "unittests")]
pub type ArrayMap = array<DirectHandle<Map>, 7>;

#[cfg(feature = "v8")]
pub type ArrayName2 = array<DirectHandle<Name>, 2>;

#[cfg(feature = "v8")]
pub type ArrayName3 = array<DirectHandle<Name>, 3>;

#[cfg(feature = "v8")]
pub type ArrayObjectDirectHandle1 = array<DirectHandle<objects::Object>, 1>;

#[cfg(feature = "v8")]
pub type ArrayObjectDirectHandle2 = array<DirectHandle<objects::Object>, 2>;

#[cfg(feature = "unittests")]
pub type ArrayObjectDirectHandle3 = array<DirectHandle<objects::Object>, 3>;

#[cfg(feature = "unittests")]
pub type ArrayObjectDirectHandle4 = array<DirectHandle<objects::Object>, 4>;

#[cfg(feature = "v8")]
pub type ArrayMapRef3 = array<SmallZoneVector<MapRef, 2>, 3>;

#[cfg(feature = "v8")]
pub type ArrayMapRef4 = array<SmallZoneVector<MapRef, 2>, 4>;

#[cfg(feature = "builtins")]
pub type ArrayObjectTNode = array<TNode<objects::Object>, 4>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_1 = array<V<WordWithBits<32>>, 1>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_2 = array<V<WordWithBits<32>>, 2>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_3 = array<V<WordWithBits<32>>, 3>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_4 = array<V<WordWithBits<32>>, 4>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_5 = array<V<WordWithBits<32>>, 5>;

#[cfg(feature = "unittests")]
pub type ArrayWord32_6 = array<V<WordWithBits<32>>, 6>;

#[cfg(feature = "v8")]
pub type ArrayGapMoveTargets = array<GapMoveTargets<Register>, 16>;

#[cfg(feature = "v8")]
pub type ArrayGapMoveTargets_2 = array<GapMoveTargets<XMMRegister>, 16>;

#[cfg(feature = "unittests")]
impl New for array<BasicMemberGCedWithDestructor, 16> {
    #[inline(always)]
    unsafe fn new() -> Self { array::<BasicMemberGCedWithDestructor, 16>::new_2() }
}

#[cfg(feature = "unittests")]
impl New for ArrayMap {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayMap::new_2() }
}

#[cfg(feature = "v8")]
impl New for array<LifetimePosition, 32> {
    #[inline(always)]
    unsafe fn new() -> Self { array::<LifetimePosition, 32>::new_2() }
}

#[cfg(feature = "unittests")]
impl New for ArrayWord32_5 {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayWord32_5::new_2() }
}

#[cfg(feature = "unittests")]
impl New for ArrayWord32_6 {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayWord32_6::new_2() }
}

impl<_Tp: Copy, const SIZE: usize> Construct for array<_Tp, SIZE>
where
    _Tp: scope::New,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { array::<_Tp, SIZE>::construct(this) }
}

impl<T: Copy> New for array<T, 2>
where
    T: scope::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { array::<T, 2>::new() }
}

impl<T: Copy> New for array<T, 4>
where
    T: scope::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { array::<T, 4>::new() }
}

#[cfg(feature = "unittests")]
impl New for ArrayWord32_3 {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayWord32_3::new() }
}

#[cfg(feature = "unittests")]
impl New for array<CharacterRange, 1> {
    #[inline(always)]
    unsafe fn new() -> Self { array::<CharacterRange, 1>::new() }
}

impl<_Tp: Copy, const SIZE: usize> rt::Destroy for array<_Tp, SIZE>
where
    _Tp: rt::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut array<_Tp, SIZE>) { array::<_Tp, SIZE>::destroy(this) }
}

pub trait Begin<_Tp>: Sized {
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp>;
}

impl<_Tp: Copy, const SIZE: usize> Begin<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> { array::<_Tp, SIZE>::begin(this) }
}

impl<_Tp: Copy, const SIZE: usize> small_vector::Begin<*const array<_Tp, SIZE>, __wrap_iter<*const _Tp>>
    for array<_Tp, SIZE>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __wrap_iter<*const _Tp> { array::<_Tp, SIZE>::begin_const(this) }
}

pub trait End<_Tp>: Sized {
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp>;
}

impl<_Tp: Copy, const SIZE: usize> End<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> { array::<_Tp, SIZE>::end(this) }
}

impl<_Tp: Copy, const SIZE: usize> small_vector::End<*const array<_Tp, SIZE>, __wrap_iter<*const _Tp>>
    for array<_Tp, SIZE>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __wrap_iter<*const _Tp> { array::<_Tp, SIZE>::end_const(this) }
}

impl<_Tp: Copy, const SIZE: usize> Size for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { array::<_Tp, SIZE>::size_2(this) }
}

impl<_Tp: Copy, const SIZE: usize> Index<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn index(this: *mut Self, __n: usize) -> *mut _Tp { array::<_Tp, SIZE>::index(this, __n) }
}

impl<_Tp: Copy, const SIZE: usize> vector::Index<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn index(this: *const Self, __n: usize) -> *const _Tp { array::<_Tp, SIZE>::index_const(this, __n) }
}

impl<_Tp: Copy, const SIZE: usize> Data<*mut array<_Tp, SIZE>, *mut _Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { array::<_Tp, SIZE>::data(this) }
}

impl<_Tp: Copy, const SIZE: usize> Data<*const array<_Tp, SIZE>, *const _Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const _Tp { array::<_Tp, SIZE>::data_const(this) }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Array0_3<_Tp, const N: usize> {
    pub __elems: [__empty; N],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Array0<_Tp, const N: usize> {
    pub __elems: [__empty; N],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Array0_2<_Tp> {
    pub __elems: [__empty; 8],
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy, const N: usize> Array0_3<_Tp, N> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { std::ptr::null_mut::<_Tp>() }
}

impl<_Tp: Copy> Array0_2<_Tp> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { std::ptr::null_mut::<_Tp>() }

    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy, const N: usize> Array0<_Tp, N> {
    #[inline]
    pub unsafe fn data_const(self) -> *const _Tp { std::ptr::null::<_Tp>() }

    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy> Array0<_Tp, 1> {
    #[inline]
    pub unsafe fn begin_const(self) -> __wrap_iter<*const _Tp> { __wrap_iter::<*const _Tp>::with_x(self.data_const()) }

    #[inline]
    pub unsafe fn end_const(self) -> __wrap_iter<*const _Tp> { __wrap_iter::<*const _Tp>::with_x(self.data_const()) }

    #[inline]
    pub unsafe fn index_const(self, p1: usize) -> *const _Tp {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr());
    }
}

impl<_Tp: Copy, const N: usize> Data<*mut Array0_3<_Tp, N>, *mut _Tp> for Array0_3<_Tp, N> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { Array0_3::<_Tp, N>::data(this) }
}

impl<_Tp: Copy> Data<*mut Array0_2<_Tp>, *mut _Tp> for Array0_2<_Tp> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { Array0_2::<_Tp>::data(this) }
}

#[cfg(feature = "v8")]
impl Begin<*mut ValueNode> for Array0_2<*mut ValueNode> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> { Array0_2::<*mut ValueNode>::begin(this) }
}

#[cfg(feature = "v8")]
impl End<*mut ValueNode> for Array0_2<*mut ValueNode> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> { Array0_2::<*mut ValueNode>::end(this) }
}

#[cfg(feature = "v8")]
impl Index<*mut Node> for Array0_2<*mut Node> {
    #[inline(always)]
    unsafe fn index(this: *mut Self, p1: usize) -> *mut *mut Node { Array0_2::<*mut Node>::index(this, p1) }
}

#[inline]
pub unsafe fn eq<_Tp: Copy, const SIZE: usize>(__x: *const array<_Tp, SIZE>, __y: *const array<_Tp, SIZE>) -> bool {
    equal_str::<_Tp>(
        array::<_Tp, SIZE>::begin_const(__x),
        array::<_Tp, SIZE>::end_const(__x),
        array::<_Tp, SIZE>::begin_const(__y),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get<const SIZE: usize, const IP: usize>(__a: *mut array<Register, SIZE>) -> *mut Register {
    &raw mut (*__a).__elems[IP]
}

#[inline]
pub unsafe fn get_a<_Tp: Copy, const SIZE: usize, const IP: usize>(__a: *const array<_Tp, SIZE>) -> *const _Tp {
    &raw const (*__a).__elems[IP]
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_move<const SIZE: usize, const IP: usize>(__a: *mut array<Register, SIZE>) -> *mut Register {
    &raw mut (*__a).__elems[IP]
}

pub trait ToArrayRvalueImpl_6<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize) -> array<_Tp, 1>;
}

pub trait ToArrayRvalueImpl_4<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0<usize>) -> array<_Tp, 2>;
}

pub trait ToArrayRvalueImpl<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> array<_Tp, 3>;
}

pub trait ToArrayRvalueImpl_5<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0_2<usize>) -> array<_Tp, 4>;
}

pub trait ToArrayRvalueImpl_2<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_3<usize>) -> array<_Tp, 5>;
}

#[cfg(feature = "v8")]
pub trait ToArrayRvalueImpl_3<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize1) -> array<_Tp, 6>;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_6<_Tp: Copy>(__arr: *mut [_Tp; 6], p2: IntegerSequenceUsize1) -> array<_Tp, 6> {
    array::<_Tp, 6> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl<_Tp: Copy>(__arr: *mut [_Tp; 2], p2: IntegerSequence0<usize>) -> array<_Tp, 2> {
    array::<_Tp, 2> { __elems: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_4<_Tp: Copy>(
    __arr: *mut [_Tp; 4],
    p2: IntegerSequence0_2<usize>,
) -> array<_Tp, 4> {
    array::<_Tp, 4> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_1<T: Copy>(
    __arr: *mut [Local<T>; 1],
    p2: IntegerSequenceUsize,
) -> array<Local<T>, 1> {
    array::<Local<T>, 1> { __elems: [(*__arr)[0]] }
}

#[cfg(feature = "unittests")]
impl ToArrayRvalueImpl_6<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 1] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize) -> ArrayStringView1 {
        crate::test_::unittests::copies::lib::array::__to_array_rvalue_impl_1(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl ToArrayRvalueImpl_4<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 2] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0<usize>) -> ArrayStringView2 {
        __to_array_rvalue_impl_2(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl ToArrayRvalueImpl<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 3] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> ArrayStringView3 {
        __to_array_rvalue_impl_3(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl ToArrayRvalueImpl_5<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 4] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0_2<usize>) -> ArrayStringView4 {
        crate::src::copies::lib::array::__to_array_rvalue_impl_4(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl ToArrayRvalueImpl_2<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 5] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_3<usize>) -> ArrayStringView5 {
        __to_array_rvalue_impl_5(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl ToArrayRvalueImpl_3<basic_string_view<i8, CharTraitsI8>> for *const [basic_string_view<i8, CharTraitsI8>; 6] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize1) -> ArrayStringView6 {
        crate::src::copies::lib::array::__to_array_rvalue_impl_6(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ToArrayRvalueImpl_3<_Tp> for *mut [_Tp; 6] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize1) -> array<_Tp, 6> {
        __to_array_rvalue_impl_6::<_Tp>(__arr, p2)
    }
}

impl<_Tp: Copy> ToArrayRvalueImpl_4<_Tp> for *mut [_Tp; 2] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0<usize>) -> array<_Tp, 2> {
        __to_array_rvalue_impl::<_Tp>(__arr, p2)
    }
}

impl<_Tp: Copy> ToArrayRvalueImpl_5<_Tp> for *mut [_Tp; 4] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequence0_2<usize>) -> array<_Tp, 4> {
        __to_array_rvalue_impl_4::<_Tp>(__arr, p2)
    }
}

#[cfg(feature = "unittests")]
impl ToArrayRvalueImpl_2<u8> for *mut [u8; 5] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_3<usize>) -> array<u8, 5> {
        crate::test_::unittests::copies::lib::array::__to_array_rvalue_impl_5(__arr, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ToArrayRvalueImpl_6<Local<T>> for *mut [Local<T>; 1] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: IntegerSequenceUsize) -> array<Local<T>, 1> {
        __to_array_rvalue_impl_1::<T>(__arr, p2)
    }
}

#[cfg(feature = "cctest")]
impl ToArrayRvalueImpl<Local<Value>> for *mut [Local<Value>; 3] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> ArrayValue3 {
        crate::test_::cctest::copies::lib::array::__to_array_rvalue_impl_3(__arr, p2)
    }
}

#[inline]
pub unsafe fn to_array<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 1>
where
    T: ToArrayRvalueImpl_6<_Tp>,
{
    <T as ToArrayRvalueImpl_6<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(IntegerSequenceUsize))
}

#[inline]
pub unsafe fn to_array_2<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 2>
where
    T: ToArrayRvalueImpl_4<_Tp>,
{
    <T as ToArrayRvalueImpl_4<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(IntegerSequence0<usize>))
}

#[inline]
pub unsafe fn to_array_3<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 3>
where
    T: ToArrayRvalueImpl<_Tp>,
{
    <T as ToArrayRvalueImpl<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn to_array_4<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 4>
where
    T: ToArrayRvalueImpl_5<_Tp>,
{
    <T as ToArrayRvalueImpl_5<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(IntegerSequence0_2<usize>))
}

#[inline]
pub unsafe fn to_array_5<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 5>
where
    T: ToArrayRvalueImpl_2<_Tp>,
{
    <T as ToArrayRvalueImpl_2<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_3<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn to_array_6<T: Copy, _Tp: Copy>(__arr: T) -> array<_Tp, 6>
where
    T: ToArrayRvalueImpl_3<_Tp>,
{
    <T as ToArrayRvalueImpl_3<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(IntegerSequenceUsize1))
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_0965, _AllocatorDestroyRangeReverse_0ac5, _AllocatorDestroyRangeReverse_0e26,
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_2935, _AllocatorDestroyRangeReverse_40bd,
    _AllocatorDestroyRangeReverse_6ada, _AllocatorDestroyRangeReverse_7652, _AllocatorDestroyRangeReverse_7fb3,
    _AllocatorDestroyRangeReverse_80ea, _AllocatorDestroyRangeReverse_8d96, _AllocatorDestroyRangeReverse_9be8,
    _AllocatorDestroyRangeReverse_9d57, _AllocatorDestroyRangeReverse_a3a9, _AllocatorDestroyRangeReverse_a9cb,
    _AllocatorDestroyRangeReverse_acf6, _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr,
    _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
    _AllocatorDestroyRangeReverse_d905, _AllocatorDestroyRangeReverse_e252, _AllocatorDestroyRangeReverse_eb67,
    _AllocatorDestroyRangeReverse_ed95, __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2,
};
use crate::lib::__utility::exception_guard::__exception_guard_exceptions;
use crate::lib::__vector::vector::{
    GenericParameters___destroy_vector, LabelDeclarationVector___destroy_vector,
    __Cr_vector_Block_ptr___destroy_vector_5530a, __Cr_vector_Expression_ptr___destroy_vector_324a8,
    __Cr_vector_Identifier_ptr___destroy_vector_4d5e0, __Cr_vector_Statement_ptr___destroy_vector_8c19c,
    vector_Binding_LocalLabel_ptr___destroy_vector, vector_ConditionalAnnotation___destroy_vector,
    vector_Declarable_ptr___destroy_vector, vector_Declaration_ptr___destroy_vector,
    vector_DefinitionLocation___destroy_vector, vector_ElementOfImplCorpusType___destroy_vector,
    vector_Symbol_ptr___destroy_vector, vector_TemplateParameter___destroy_vector, vector_TypeChecker___destroy_vector,
    vector_TypeExpression_ptr___destroy_vector, vector_VisitResult___destroy_vector,
    vector_const_JsonObject_ptr___destroy_vector, vector_const_Type_ptr___destroy_vector,
    vector_optional_const_Type_ptr___destroy_vector, vector_pair_GenericCallable_ptr_string___destroy_vector,
    vector_pair_string_string___destroy_vector, vector_string___destroy_vector,
};

// __exception_guard is a helper class for writing code with the strong exception guarantee.
//
// When writing code that can throw an exception, one can store rollback instructions in an
// exception guard so that if an exception is thrown at any point during the lifetime of the
// exception guard, it will be rolled back automatically. When the exception guard is done, one
// must mark it as being complete so it isn't rolled back when the exception guard is destroyed.
//
// Exception guards are not default constructible, they can't be copied or assigned to, but
// they can be moved around for convenience.
//
// __exception_guard is a no-op in -fno-exceptions mode to produce better code-gen. This means
// that we don't provide the strong exception guarantees. However, Clang doesn't generate cleanup
// code with exceptions disabled, so even if we wanted to provide the strong exception guarantees
// we couldn't. This is also only relevant for constructs with a stack of
// -fexceptions > -fno-exceptions > -fexceptions code, since the exception can't be caught where
// exceptions are disabled. While -fexceptions > -fno-exceptions is quite common
// (e.g. libc++.dylib > -fno-exceptions), having another layer with exceptions enabled seems a lot
// less common, especially one that tries to catch an exception through -fno-exceptions code.
//
// __exception_guard can help greatly simplify code that would normally be cluttered by
// `#if _LIBCPP_HAS_EXCEPTIONS`. For example:
//
//    template <class Iterator, class Size, class OutputIterator>
//    Iterator uninitialized_copy_n(Iterator iter, Size n, OutputIterator out) {
//        typedef typename iterator_traits<Iterator>::value_type value_type;
//        __exception_guard guard([start=out, &out] {
//            std::destroy(start, out);
//        });
//
//        for (; n > 0; ++iter, ++out, --n) {
//            ::new ((void*)std::addressof(*out)) value_type(*iter);
//        }
//        guard.__complete();
//        return out;
//    }
//

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_17d7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_17d7>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_17d7>::__Cr_dtor_2abe2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a3a9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a3a9>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_a3a9>::__Cr_dtor_1c83c(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7652> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7652>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_7652>::__Cr_dtor_29871(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>,
    ) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__Cr_dtor_91c4a(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0e26> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0e26>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0e26>::__Cr_dtor_7002a(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr>,
    ) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr>::__Cr_dtor_249ac(
            this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_2935> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_2935>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_2935>::__Cr_dtor_3d455(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9be8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9be8>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_9be8>::__Cr_dtor_f4ae0(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2>,
    ) {
        __exception_guard_exceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2>::__Cr_dtor_7db25(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a9cb> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a9cb>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_a9cb>::__Cr_dtor_46673(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9d57> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9d57>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_9d57>::__Cr_dtor_a3c85(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>,
    ) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>::__Cr_dtor_b428f(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_eb67> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_eb67>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_eb67>::__Cr_dtor_d8f45(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_acf6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_acf6>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_acf6>::__Cr_dtor_0eafa(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_e252> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_e252>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_e252>::__Cr_dtor_876b8(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_80ea> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_80ea>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_80ea>::__Cr_dtor_d9bb5(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_40bd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_40bd>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_40bd>::__Cr_dtor_84227(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_d905> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_d905>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_d905>::__Cr_dtor_67bf1(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7fb3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7fb3>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_7fb3>::__Cr_dtor_1106d(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_8d96>::__Cr_dtor_88803(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0ac5>::__Cr_dtor_b4f75(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_ed95> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_ed95>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_ed95>::__Cr_dtor_b0347(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0965> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0965>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0965>::__Cr_dtor_55ff6(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<_AllocatorDestroyRangeReverse_6ada> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<_AllocatorDestroyRangeReverse_6ada>) {
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_6ada>::__Cr_dtor_15a95(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_const_JsonObject_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_const_JsonObject_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_const_JsonObject_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_const_Type_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_const_Type_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_const_Type_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_optional_const_Type_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_optional_const_Type_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_optional_const_Type_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_pair_string_string___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_pair_string_string___destroy_vector>) {
        __exception_guard_exceptions::<vector_pair_string_string___destroy_vector>::__Cr_dtor_cca3e(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_pair_GenericCallable_ptr_string___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<vector_pair_GenericCallable_ptr_string___destroy_vector>,
    ) {
        __exception_guard_exceptions::<vector_pair_GenericCallable_ptr_string___destroy_vector>::__Cr_dtor_e3227(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_string___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_string___destroy_vector>) {
        __exception_guard_exceptions::<vector_string___destroy_vector>::__Cr_dtor_85fc3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_ElementOfImplCorpusType___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_ElementOfImplCorpusType___destroy_vector>) {
        __exception_guard_exceptions::<vector_ElementOfImplCorpusType___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_Binding_LocalLabel_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_Binding_LocalLabel_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_Binding_LocalLabel_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<__Cr_vector_Block_ptr___destroy_vector_5530a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<__Cr_vector_Block_ptr___destroy_vector_5530a>) {
        __exception_guard_exceptions::<__Cr_vector_Block_ptr___destroy_vector_5530a>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_ConditionalAnnotation___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_ConditionalAnnotation___destroy_vector>) {
        __exception_guard_exceptions::<vector_ConditionalAnnotation___destroy_vector>::__Cr_dtor_eb62f(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_Declarable_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_Declarable_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_Declarable_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_Declaration_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_Declaration_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_Declaration_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_DefinitionLocation___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_DefinitionLocation___destroy_vector>) {
        __exception_guard_exceptions::<vector_DefinitionLocation___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<__Cr_vector_Expression_ptr___destroy_vector_324a8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<__Cr_vector_Expression_ptr___destroy_vector_324a8>) {
        __exception_guard_exceptions::<__Cr_vector_Expression_ptr___destroy_vector_324a8>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<GenericParameters___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<GenericParameters___destroy_vector>) {
        __exception_guard_exceptions::<GenericParameters___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<__Cr_vector_Identifier_ptr___destroy_vector_4d5e0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<__Cr_vector_Identifier_ptr___destroy_vector_4d5e0>) {
        __exception_guard_exceptions::<__Cr_vector_Identifier_ptr___destroy_vector_4d5e0>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<LabelDeclarationVector___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<LabelDeclarationVector___destroy_vector>) {
        __exception_guard_exceptions::<LabelDeclarationVector___destroy_vector>::__Cr_dtor_c1070(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<__Cr_vector_Statement_ptr___destroy_vector_8c19c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<__Cr_vector_Statement_ptr___destroy_vector_8c19c>) {
        __exception_guard_exceptions::<__Cr_vector_Statement_ptr___destroy_vector_8c19c>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_Symbol_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_Symbol_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_Symbol_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_TypeChecker___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_TypeChecker___destroy_vector>) {
        __exception_guard_exceptions::<vector_TypeChecker___destroy_vector>::__Cr_dtor_5be0a(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_TypeExpression_ptr___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_TypeExpression_ptr___destroy_vector>) {
        __exception_guard_exceptions::<vector_TypeExpression_ptr___destroy_vector>::__Cr_dtor_85e6b(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_VisitResult___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_VisitResult___destroy_vector>) {
        __exception_guard_exceptions::<vector_VisitResult___destroy_vector>::__Cr_dtor_2dd2a(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<vector_TemplateParameter___destroy_vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<vector_TemplateParameter___destroy_vector>) {
        __exception_guard_exceptions::<vector_TemplateParameter___destroy_vector>::__Cr_dtor_3bf03(this)
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_17d7> {
    #[inline]
    pub unsafe fn __Cr_dtor_2abe2(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_17d7::__Cr_call_const_9514e(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a3a9> {
    #[inline]
    pub unsafe fn __Cr_dtor_1c83c(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_a3a9::__Cr_call_const_57122(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7652> {
    #[inline]
    pub unsafe fn __Cr_dtor_29871(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_7652::__Cr_call_const_25e7c(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr> {
    #[inline]
    pub unsafe fn __Cr_dtor_91c4a(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_call_const_ae461(
                &raw const (*this).__rollback_,
            );
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0e26> {
    #[inline]
    pub unsafe fn __Cr_dtor_7002a(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0e26::__Cr_call_const_a42c9(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr> {
    #[inline]
    pub unsafe fn __Cr_dtor_249ac(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr::__Cr_call_const_b8589(
                &raw const (*this).__rollback_,
            );
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_2935> {
    #[inline]
    pub unsafe fn __Cr_dtor_3d455(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_2935::__Cr_call_const_08a11(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9be8> {
    #[inline]
    pub unsafe fn __Cr_dtor_f4ae0(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_9be8::__Cr_call_const_ef873(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2> {
    #[inline]
    pub unsafe fn __Cr_dtor_7db25(this: *mut Self) {
        if !(*this).__completed_ {
            __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2::__Cr_call_const_15f66(
                &raw const (*this).__rollback_,
            );
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_a9cb> {
    #[inline]
    pub unsafe fn __Cr_dtor_46673(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_a9cb::__Cr_call_const_3a59f(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_9d57> {
    #[inline]
    pub unsafe fn __Cr_dtor_a3c85(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_9d57::__Cr_call_const_2493b(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr> {
    #[inline]
    pub unsafe fn __Cr_dtor_b428f(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::__Cr_call_const_6f016(
                &raw const (*this).__rollback_,
            );
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_eb67> {
    #[inline]
    pub unsafe fn __Cr_dtor_d8f45(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_eb67::__Cr_call_const_77dd8(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_acf6> {
    #[inline]
    pub unsafe fn __Cr_dtor_0eafa(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_acf6::__Cr_call_const_38e08(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_e252> {
    #[inline]
    pub unsafe fn __Cr_dtor_876b8(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_e252::__Cr_call_const_51367(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_80ea> {
    #[inline]
    pub unsafe fn __Cr_dtor_d9bb5(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_80ea::__Cr_call_const_e3f2e(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_40bd> {
    #[inline]
    pub unsafe fn __Cr_dtor_84227(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_40bd::__Cr_call_const_edf1a(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_d905> {
    #[inline]
    pub unsafe fn __Cr_dtor_67bf1(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_d905::__Cr_call_const_31cfb(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_7fb3> {
    #[inline]
    pub unsafe fn __Cr_dtor_1106d(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_7fb3::__Cr_call_const_e435b(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96> {
    #[inline]
    pub unsafe fn __Cr_dtor_88803(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_8d96::__Cr_call_const_8b07b(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5> {
    #[inline]
    pub unsafe fn __Cr_dtor_b4f75(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0ac5::__Cr_call_const_e77ec(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_ed95> {
    #[inline]
    pub unsafe fn __Cr_dtor_b0347(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_ed95::__Cr_call_const_08a1f(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_0965> {
    #[inline]
    pub unsafe fn __Cr_dtor_55ff6(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0965::__Cr_call_const_7f9f9(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<_AllocatorDestroyRangeReverse_6ada> {
    #[inline]
    pub unsafe fn __Cr_dtor_15a95(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_6ada::__Cr_call_const_c5588(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_pair_string_string___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_cca3e(this: *mut Self) {
        if !(*this).__completed_ {
            vector_pair_string_string___destroy_vector::__Cr_call_51fb6(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_pair_GenericCallable_ptr_string___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_e3227(this: *mut Self) {
        if !(*this).__completed_ {
            vector_pair_GenericCallable_ptr_string___destroy_vector::__Cr_call_7950e(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_string___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_85fc3(this: *mut Self) {
        if !(*this).__completed_ {
            vector_string___destroy_vector::__Cr_call_5d0fe(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_ConditionalAnnotation___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_eb62f(this: *mut Self) {
        if !(*this).__completed_ {
            vector_ConditionalAnnotation___destroy_vector::__Cr_call_712ff(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<LabelDeclarationVector___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_c1070(this: *mut Self) {
        if !(*this).__completed_ {
            LabelDeclarationVector___destroy_vector::__Cr_call_c342a(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_TypeChecker___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_5be0a(this: *mut Self) {
        if !(*this).__completed_ {
            vector_TypeChecker___destroy_vector::__Cr_call_95959(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_VisitResult___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_2dd2a(this: *mut Self) {
        if !(*this).__completed_ {
            vector_VisitResult___destroy_vector::__Cr_call_85c9f(&raw mut (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<vector_TemplateParameter___destroy_vector> {
    #[inline]
    pub unsafe fn __Cr_dtor_3bf03(this: *mut Self) {
        if !(*this).__completed_ {
            vector_TemplateParameter___destroy_vector::__Cr_call_f4c3b(&raw mut (*this).__rollback_);
        }
    }
}

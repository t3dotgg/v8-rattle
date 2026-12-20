// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-assembler-inl.h, src/maglev/maglev-assembler.cc, src/maglev/maglev-assembler.h
// What libv8.so has in another form than src/maglev/maglev_assembler.rs, or alone.

use super::*;
use crate::lib::tuple::{
    TupleMaglevAssemblerCheckDerivedConstructResult, TupleMaglevAssemblerMoveCheckDerivedConstructResult,
    TupleMaglevAssemblerMoveThrowIfNotCallable, TupleMaglevAssemblerMoveThrowIfNotSuperConstructor,
    TupleMaglevAssemblerMoveThrowReferenceErrorIfTdzHole, TupleMaglevAssemblerMoveThrowSuperAlreadyCalledIfNotTdzHole,
    TupleMaglevAssemblerMoveThrowSuperNotCalledIfTdzHole, TupleMaglevAssemblerThrowIfNotCallable,
    TupleMaglevAssemblerThrowIfNotSuperConstructor, TupleMaglevAssemblerThrowReferenceErrorIfTdzHole,
    TupleMaglevAssemblerThrowSuperAlreadyCalledIfNotTdzHole, TupleMaglevAssemblerThrowSuperNotCalledIfTdzHole,
    TupleRegisterRef, __tuple_leaf,
};

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        tuple_1_2<*mut CheckDerivedConstructResult>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
            *mut TupleMaglevAssemblerCheckDerivedConstructResult,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerCheckDerivedConstructResult,
                TupleMaglevAssemblerMoveCheckDerivedConstructResult,
                *mut CheckDerivedConstructResult,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        tuple_1_2<*mut ThrowIfNotCallable>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
            *mut TupleMaglevAssemblerThrowIfNotCallable,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerThrowIfNotCallable,
                TupleMaglevAssemblerMoveThrowIfNotCallable,
                *mut ThrowIfNotCallable,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        tuple_1_2<*mut ThrowIfNotSuperConstructor>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
            *mut TupleMaglevAssemblerThrowIfNotSuperConstructor,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerThrowIfNotSuperConstructor,
                TupleMaglevAssemblerMoveThrowIfNotSuperConstructor,
                *mut ThrowIfNotSuperConstructor,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
            *mut TupleMaglevAssemblerThrowReferenceErrorIfTdzHole,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerThrowReferenceErrorIfTdzHole,
                TupleMaglevAssemblerMoveThrowReferenceErrorIfTdzHole,
                *mut ThrowReferenceErrorIfTdzHole,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
            *mut TupleMaglevAssemblerThrowSuperAlreadyCalledIfNotTdzHole,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerThrowSuperAlreadyCalledIfNotTdzHole,
                TupleMaglevAssemblerMoveThrowSuperAlreadyCalledIfNotTdzHole,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
    >
{
    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            _,
            _,
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
            *mut TupleMaglevAssemblerThrowSuperNotCalledIfTdzHole,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                _,
                _,
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleMaglevAssemblerThrowSuperNotCalledIfTdzHole,
                TupleMaglevAssemblerMoveThrowSuperNotCalledIfTdzHole,
                *mut ThrowSuperNotCalledIfTdzHole,
                *mut MaglevAssembler,
                __integer_sequence_0,
                *mut *mut MaglevAssembler,
            >(
                &mut make_tuple_with_arg::<*mut *mut MaglevAssembler, _, tuple_1_2<*mut MaglevAssembler>>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

pub unsafe fn move_arguments_for_builtin_move<
    const BUILTIN: i32,
    Args1: Copy,
    T: Copy,
    const N: usize,
    const M: usize,
    U: Copy,
    V: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Args1,
) where
    *mut tuple_2<*mut Input, *mut Args1, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut Args1>>: TupleDrop<T, N>,
    *mut T:
        TupleHead<T, M, Input, U> + TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::new_0(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <*mut tuple_2<*mut Input, *mut Args1, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut Args1>> as TupleDrop<
            T,
            N,
        >>::tuple_drop(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = <*mut T as TupleHead<T, M, Input, U>>::tuple_head(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut T as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Input, Args1> { masm: &raw mut masm, _of: PhantomData });
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_register<const BUILTIN: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_2: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleRegisterRef::new(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop::<0, _, crate::src::copies::lib::tuple::TupleRegisterRegister>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref::<_, _, _, _, _, 1>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, *mut Register, *mut Register> {
            masm: &raw mut masm,
            _of: PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

impl<Args1: Copy, const BUILTIN: i32, T: Copy, const N: usize, const M: usize, U: Copy, V: Copy>
    MoveArgumentsForBuiltinWithArgs<Input, Args1, BUILTIN, Input, Args1, T, N, M, U, V> for *mut MaglevAssembler
where
    *mut tuple_2<*mut Input, *mut Args1, __tuple_leaf<0, *mut Input>, __tuple_leaf<1, *mut Args1>>: TupleDrop<T, N>,
    *mut T:
        TupleHead<T, M, Input, U> + TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input, args_2: *mut Args1) {
        move_arguments_for_builtin_move::<BUILTIN, Args1, T, N, M, U, V>(masm, args, args_2)
    }
}

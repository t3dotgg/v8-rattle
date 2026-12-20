// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-effects-analyzer.cc, src/builtins/builtins-effects-analyzer.h

use crate::lib::fstream::basic_ofstream;
use crate::lib::hash_table::{HashConstIteratorI32HashNodePtr, ne_hash_const_iterator};
use crate::lib::ios::ios_base;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::execution::isolate::Isolate;

// BuiltinsEffectsAnalyzer is used when compiling builtins to compute the side
// effects of builtins. Currently, it is only used to compute which builtins can
// allocate.
//
// When compiling each builtins, CsaEffectsComputationPhase computes the effects
// of this builtin and records them in BuiltinsEffectsAnalyzer by calling
// register_initial_effects. At this stage, we don't have a definitive answer for
// all builtins, since some builtins call other builtins that may not yet be
// compiled and whose effects have yet to be computed.
//
// Once we've done this for all builtins, we call
// BuiltinsEffectsAnalyzer::finalize to take into account calls to other
// builtins (eg, if builtin A doesn't directly allocate but it calls builtin B
// which can allocate, then A can allocate).
//
// Finally, BuiltinsEffectsAnalyzer::Write generates a C++ file containing a
// `bool can_allocate(Builtin)` function, which is used in Turboshaft and Maglev
// to DCHECK that correct can_allocate effects are used.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinAllocateEffect {
    Uninitialized,
    /// This builtin cannot allocate.
    No,
    /// This builtin can allocate.
    Yes,
    /// This builtin cannot directly allocate, but it calls
    /// other builtins (and we don't know yet whether those
    /// other builtins allocate or not).
    MaybeWithBuiltinCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinEffects {
    pub can_allocate: BuiltinAllocateEffect,
    pub callees: UnorderedSetI32EqualTo,
    pub is_finalized: bool,
}

impl BuiltinEffects {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            can_allocate: BuiltinAllocateEffect::Uninitialized,
            callees: UnorderedSetI32EqualTo::new(),
            is_finalized: false,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).can_allocate = (*p1).can_allocate;
        UnorderedSetI32EqualTo::construct_copy(&raw mut (*this).callees, &raw const (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).can_allocate = (*p1).can_allocate;
        UnorderedSetI32EqualTo::assign_move(&raw mut (*this).callees, &raw mut (*p1).callees);
        (*this).is_finalized = (*p1).is_finalized;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedSetI32EqualTo::destroy(&raw mut (*this).callees); }
}

impl rt::Destroy for BuiltinEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinEffects) { BuiltinEffects::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsEffectsAnalyzer {
    pub builtins_effects: [BuiltinEffects; crate::builtin_definitions::COUNT as usize],
    pub is_finalized: bool,
    /// Since builtins can be generated in parallel, updating {builtins_effects}
    /// is protected by a mutex.
    pub mutex: Mutex,
}

impl BuiltinsEffectsAnalyzer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).builtins_effects as *mut BuiltinEffects,
            rt::len(&raw const (*this).builtins_effects),
            |e_1| *e_1 = BuiltinEffects::new(),
        );
        (*this).is_finalized = false;
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        rt::destroy_array(
            &raw mut (*this).builtins_effects as *mut BuiltinEffects,
            rt::len(&raw const (*this).builtins_effects),
        );
    }

    pub unsafe fn setup(isolate: *mut Isolate) -> *mut Self {
        let analyzer = rt::operator_new(size_of::<Self>()) as *mut Self;
        *analyzer = rt::zeroed!(Self);
        Self::construct(analyzer);
        Isolate::set_builtins_effects_analyzer(isolate, analyzer);
        analyzer
    }

    pub unsafe fn tear_down(isolate: *mut Isolate) {
        let analyzer = Isolate::builtins_effects_analyzer(isolate);
        Isolate::set_builtins_effects_analyzer(isolate, std::ptr::null_mut::<Self>());
        if !analyzer.is_null() {
            Self::destroy(analyzer);
            rt::operator_delete(analyzer as *mut rt::c_void);
        }
    }

    pub unsafe fn register_initial_effects(
        this: *mut Self,
        builtin: Builtin,
        effects: BuiltinAllocateEffect,
        callees: *mut UnorderedSetI32EqualTo,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let builtin_id = builtin as usize;
        {
            rt::temp!(t, BuiltinEffects);
            BuiltinEffects::assign_move((&raw mut (*this).builtins_effects as *mut BuiltinEffects).add(builtin_id), {
                let v = t.p();
                (*v).can_allocate = effects;
                UnorderedSetI32EqualTo::construct_copy(&raw mut (*v).callees, callees);
                (*v).is_finalized = false;
                t.live()
            });
        }
    }
}

pub unsafe fn finalize_builtin(builtin: Builtin, builtins_effects: *mut BuiltinEffects) {
    let effects = builtins_effects.add(builtin as usize);
    if (*effects).is_finalized {
        return;
    }
    if matches!((*effects).can_allocate, BuiltinAllocateEffect::Uninitialized) {
        // This builtin wasn't compiled with Turbofan; we assume that it can
        // allocate.
        // TODO(dmercadier): for CPP builtins, we could have a mechanism similar as
        // Runtime functions: annotate them with can_allocate/cant_allocate and
        // enforce this with a DisallowGarbageCollection scope.
        (*effects).can_allocate = BuiltinAllocateEffect::Yes;
        (*effects).is_finalized = true;
        return;
    }
    if !matches!((*effects).can_allocate, BuiltinAllocateEffect::MaybeWithBuiltinCall) {
        (*effects).is_finalized = true;
        return;
    }
    let mut begin = UnorderedSetI32EqualTo::begin(&raw mut (*effects).callees);
    let end = UnorderedSetI32EqualTo::end(&raw mut (*effects).callees);
    while ne_hash_const_iterator::<Builtin, Builtin>(begin, end) {
        let callee = *begin.deref();
        let callee_effects = builtins_effects.add(callee as usize);
        if !(*callee_effects).is_finalized {
            // Note that we rely on builtins not recursviely calling each others. So
            // far, this always hold. If it ever stops holding, then we'll have
            // unbounded recursion here, and we can then think about fixing it.
            finalize_builtin(callee, builtins_effects);
        }
        if matches!((*callee_effects).can_allocate, BuiltinAllocateEffect::Yes) {
            (*effects).can_allocate = BuiltinAllocateEffect::Yes;
            (*effects).is_finalized = true;
            return;
        }
        HashConstIteratorI32HashNodePtr::inc(&raw mut begin);
    }
    // None of the callees can allocate.
    (*effects).can_allocate = BuiltinAllocateEffect::No;
    (*effects).is_finalized = true;
}

impl BuiltinsEffectsAnalyzer {
    pub unsafe fn finalize(this: *mut Self) {
        check!(!(*this).is_finalized, c"!is_finalized_");
        for i in 0..crate::builtin_definitions::COUNT as usize {
            finalize_builtin(i as Builtin, &raw mut (*this).builtins_effects as *mut BuiltinEffects);
            check!(
                (*(&raw mut (*this).builtins_effects as *mut BuiltinEffects).add(i)).is_finalized,
                c"builtins_effects_[i].is_finalized"
            );
        }
        (*this).is_finalized = true;
    }

    /// This file is automatically generated by `tools/dev/gen-builtins-effects.py`.
    /// Do not edit manually.
    pub unsafe fn write(this: *mut Self, file: *const i8) {
        check!((*this).is_finalized, c"is_finalized_");
        check_not_null!(file, c"(file) != nullptr");
        rt::object!(out = basic_ofstream::construct_with_s(file, ios_base::OUT));
        if basic_string_view::<i8, CharTraitsI8>::from_s(file).ends_with_str(c".rs".as_ptr()) {
            print_str(basic_ostream::shl_i32(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(out as *mut basic_ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsAnalyzer::Write). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"pub unsafe fn BuiltinCanAllocate(builtin: i32) -> bool { CAN_ALLOCATE[builtin as usize] }\n".as_ptr()), c"\n".as_ptr()), c"static CAN_ALLOCATE: [bool; ".as_ptr()), crate::builtin_definitions::COUNT), c"] = [\n".as_ptr());
            for id in 0..crate::builtin_definitions::COUNT as usize {
                let effects =
                    (&raw mut (*this).builtins_effects as *mut BuiltinEffects).add(id) as *const BuiltinEffects;
                check!((*effects).is_finalized, c"effects.is_finalized");
                print_str(
                    print_str(
                        print_str(
                            out as *mut basic_ostream,
                            if matches!((*effects).can_allocate, BuiltinAllocateEffect::Yes) {
                                rt::literal(b"    true,  // \0")
                            } else {
                                rt::literal(b"    false, // \0")
                            } as *const i8,
                        ),
                        Builtins::name(id as Builtin),
                    ),
                    c"\n".as_ptr(),
                );
            }
            print_str(out as *mut basic_ostream, c"];\n".as_ptr());
            return;
        }
        print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(out as *mut basic_ostream, c"// Copyright 2025 the V8 project authors. All rights reserved.\n".as_ptr()), c"// Use of this source code is governed by a BSD-style license that can be\n".as_ptr()), c"// found in the LICENSE file.\n".as_ptr()), c"\n".as_ptr()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".as_ptr()), c"// BuiltinsEffectsState::write in builtins.cc). Do not edit manually.\n".as_ptr()), c"\n".as_ptr()), c"#include \"src/builtins/builtins.h\"\n".as_ptr()), c"\n".as_ptr()), c"namespace v8::internal {\n".as_ptr()), c"\n".as_ptr()), c"bool BuiltinCanAllocate(Builtin builtin) {\n".as_ptr()), c"  switch (builtin) {\n".as_ptr());
        for id in 0..crate::builtin_definitions::COUNT as usize {
            rt::object!(
                effects =
                    BuiltinEffects::construct_copy((&raw mut (*this).builtins_effects as *mut BuiltinEffects).add(id))
            );
            check!((*effects).is_finalized, c"effects.is_finalized");
            print_str(
                print_str(
                    print_str(out as *mut basic_ostream, c"    case Builtin::k".as_ptr()),
                    Builtins::name(id as Builtin),
                ),
                c":\n".as_ptr(),
            );
            match (*effects).can_allocate {
                BuiltinAllocateEffect::No => {
                    print_str(out as *mut basic_ostream, c"      return false;\n".as_ptr());
                }
                BuiltinAllocateEffect::Yes => {
                    print_str(out as *mut basic_ostream, c"      return true;\n".as_ptr());
                }
                BuiltinAllocateEffect::MaybeWithBuiltinCall | BuiltinAllocateEffect::Uninitialized => {
                    unreachable!();
                }
            }
        }
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(out as *mut basic_ostream, c"    case Builtin::kNoBuiltinId:\n".as_ptr()),
                                c"      UNREACHABLE();\n".as_ptr(),
                            ),
                            c"  }\n".as_ptr(),
                        ),
                        c"  UNREACHABLE();\n".as_ptr(),
                    ),
                    c"}\n".as_ptr(),
                ),
                c"\n".as_ptr(),
            ),
            c"}  // namespace v8::internal\n".as_ptr(),
        );
        basic_ofstream::close(out);
    }
}

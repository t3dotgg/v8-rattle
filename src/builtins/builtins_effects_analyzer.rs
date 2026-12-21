// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-effects-analyzer.cc, src/builtins/builtins-effects-analyzer.h

use crate::lib::fstream::ofstream;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::ios::ios_base;
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetBuiltin;
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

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
// Finally, BuiltinsEffectsAnalyzer::write generates a C++ file containing a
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
    pub callees: UnorderedSetBuiltin,
    pub is_finalized: bool,
}

impl BuiltinEffects {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().can_allocate = other.can_allocate;
        self.callees.construct_copy(other.callees.p());
        self.m().is_finalized = other.is_finalized;
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            can_allocate: BuiltinAllocateEffect::Uninitialized,
            callees: UnorderedSetBuiltin::new(),
            is_finalized: false,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().can_allocate = other.can_allocate;
        self.callees.assign_move(other.callees.p());
        self.m().is_finalized = other.is_finalized;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.callees.destroy(); }
}

impl rt::Destroy for BuiltinEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinEffects) { BuiltinEffects::destroy(&*this) }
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
    pub unsafe fn construct(&self) {
        rt::construct_array(
            self.builtins_effects.p().cast::<BuiltinEffects>(),
            rt::len(self.builtins_effects.p()),
            |e_1| *e_1.m() = BuiltinEffects::new(),
        );
        self.m().is_finalized = false;
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        rt::destroy_array(self.builtins_effects.p().cast::<BuiltinEffects>(), rt::len(self.builtins_effects.p()));
    }

    pub unsafe fn setup(isolate: Ptr<Isolate>) -> Ptr<Self> {
        let analyzer = rt::operator_new(size_of::<Self>()).cast::<Self>();
        *analyzer.m() = rt::zeroed!(Self);
        analyzer.construct();
        isolate.set_builtins_effects_analyzer(analyzer);
        analyzer
    }

    pub unsafe fn tear_down(isolate: Ptr<Isolate>) {
        let analyzer = isolate.builtins_effects_analyzer();
        // DCHECK(analyzer->is_finalized());
        isolate.set_builtins_effects_analyzer(Ptr::null());
        if !analyzer.is_null() {
            analyzer.destroy();
            rt::operator_delete(analyzer.cast::<rt::c_void>());
        }
    }

    pub unsafe fn register_initial_effects(
        &self,
        builtin: Builtin,
        effects: BuiltinAllocateEffect,
        callees: Ptr<UnorderedSetBuiltin>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let builtin_id = builtin as usize;
        rt::temp!(t, BuiltinEffects);
        self.builtins_effects.p().cast::<BuiltinEffects>().add(builtin_id).assign_move({
            let v = t.p();
            v.m().can_allocate = effects;
            v.callees.construct_copy(callees);
            v.m().is_finalized = false;
            t.live()
        });
    }
}

pub unsafe fn finalize_builtin(builtin: Builtin, builtins_effects: Ptr<BuiltinEffects>) {
    let effects = builtins_effects.add(builtin as usize);
    if effects.is_finalized {
        return;
    }
    if matches!(effects.can_allocate, BuiltinAllocateEffect::Uninitialized) {
        // This builtin wasn't compiled with Turbofan; we assume that it can
        // allocate.
        // TODO(dmercadier): for CPP builtins, we could have a mechanism similar as
        // Runtime functions: annotate them with can_allocate/cant_allocate and
        // enforce this with a DisallowGarbageCollection scope.
        effects.m().can_allocate = BuiltinAllocateEffect::Yes;
        effects.m().is_finalized = true;
        return;
    }
    if !matches!(effects.can_allocate, BuiltinAllocateEffect::MaybeWithBuiltinCall) {
        effects.m().is_finalized = true;
        return;
    }
    let begin = effects.callees.begin_mut();
    let end = effects.callees.end_mut();
    while ne_hash_const_iterator(begin, end) {
        let callee = *begin.deref();
        let callee_effects = builtins_effects.add(callee as usize);
        if !callee_effects.is_finalized {
            // Note that we rely on builtins not recursviely calling each others. So
            // far, this always hold. If it ever stops holding, then we'll have
            // unbounded recursion here, and we can then think about fixing it.
            finalize_builtin(callee, builtins_effects);
        }
        if matches!(callee_effects.can_allocate, BuiltinAllocateEffect::Yes) {
            effects.m().can_allocate = BuiltinAllocateEffect::Yes;
            effects.m().is_finalized = true;
            return;
        }
        begin.inc();
    }
    // None of the callees can allocate.
    effects.m().can_allocate = BuiltinAllocateEffect::No;
    effects.m().is_finalized = true;
}

impl BuiltinsEffectsAnalyzer {
    pub unsafe fn finalize(&self) {
        check!(!self.is_finalized, c"!is_finalized_");
        for i in 0..crate::builtin_definitions::COUNT as usize {
            finalize_builtin(i as Builtin, self.builtins_effects.p().cast());
            check!(
                self.builtins_effects.p().cast::<BuiltinEffects>().add(i).is_finalized,
                c"builtins_effects_[i].is_finalized"
            );
        }
        self.m().is_finalized = true;
    }

    /// This file is automatically generated by `tools/dev/gen-builtins-effects.py`.
    /// Do not edit manually.
    pub unsafe fn write(&self, file: Ptr<i8>) {
        check!(self.is_finalized, c"is_finalized_");
        check_not_null!(file, c"(file) != nullptr");
        rt::object!(out = ofstream::construct_with_c_str(file, ios_base::OUT));
        if string_view::from_value(file).ends_with_str(c".rs".p()) {
            print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(out.cast(), c"// Copyright 2025 the V8 project authors. All rights reserved.\n".p()), c"// Use of this source code is governed by a BSD-style license that can be\n".p()), c"// found in the LICENSE file.\n".p()), c"\n".p()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".p()), c"// BuiltinsEffectsAnalyzer::Write). Do not edit manually.\n".p()), c"\n".p()), c"pub unsafe fn BuiltinCanAllocate(builtin: i32) -> bool { CAN_ALLOCATE[builtin as usize] }\n".p()), c"\n".p()), c"static CAN_ALLOCATE: [bool; ".p()).shl_i32(crate::builtin_definitions::COUNT), c"] = [\n".p());
            for id in 0..crate::builtin_definitions::COUNT as usize {
                let effects = self.builtins_effects.p().cast::<BuiltinEffects>().add(id);
                check!(effects.is_finalized, c"effects.is_finalized");
                print_str(
                    print_str(
                        print_str(
                            out.cast(),
                            (if matches!(effects.can_allocate, BuiltinAllocateEffect::Yes) {
                                Ptr::new(rt::literal(b"    true,  // \0"))
                            } else {
                                Ptr::new(rt::literal(b"    false, // \0"))
                            })
                            .cast(),
                        ),
                        Builtins::name(id as Builtin),
                    ),
                    c"\n".p(),
                );
            }
            print_str(out.cast(), c"];\n".p());
            return;
        }
        print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(out.cast(), c"// Copyright 2025 the V8 project authors. All rights reserved.\n".p()), c"// Use of this source code is governed by a BSD-style license that can be\n".p()), c"// found in the LICENSE file.\n".p()), c"\n".p()), c"// This file is automatically generated by mksnapshot (more precisely, by\n".p()), c"// BuiltinsEffectsState::write in builtins.cc). Do not edit manually.\n".p()), c"\n".p()), c"#include \"src/builtins/builtins.h\"\n".p()), c"\n".p()), c"namespace v8::internal {\n".p()), c"\n".p()), c"bool BuiltinCanAllocate(Builtin builtin) {\n".p()), c"  switch (builtin) {\n".p());
        for id in 0..crate::builtin_definitions::COUNT as usize {
            rt::object!(
                effects = BuiltinEffects::construct_copy(self.builtins_effects.p().cast::<BuiltinEffects>().add(id))
            );
            check!(effects.is_finalized, c"effects.is_finalized");
            print_str(
                print_str(print_str(out.cast(), c"    case Builtin::k".p()), Builtins::name(id as Builtin)),
                c":\n".p(),
            );
            match effects.can_allocate {
                BuiltinAllocateEffect::No => {
                    print_str(out.cast(), c"      return false;\n".p());
                }
                BuiltinAllocateEffect::Yes => {
                    print_str(out.cast(), c"      return true;\n".p());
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
                                print_str(out.cast(), c"    case Builtin::kNoBuiltinId:\n".p()),
                                c"      UNREACHABLE();\n".p(),
                            ),
                            c"  }\n".p(),
                        ),
                        c"  UNREACHABLE();\n".p(),
                    ),
                    c"}\n".p(),
                ),
                c"\n".p(),
            ),
            c"}  // namespace v8::internal\n".p(),
        );
        out.close();
    }
}

// siginfo constants.  Linux version.
// Copyright (C) 1997-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/siginfo-consts.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Most of these constants are uniform across all architectures, but there
// is one exception.

/// Values for `si_code'.  Positive values are reserved for kernel-generated
/// signals.
pub type Enum_2 = i32;
pub const SI_ASYNCNL: Enum_2 = -60;
pub const SI_DETHREAD: Enum_2 = -7;
pub const SI_TKILL: Enum_2 = -6;
pub const SI_SIGIO: Enum_2 = -5;
pub const SI_ASYNCIO: Enum_2 = -4;
pub const SI_MESGQ: Enum_2 = -3;
pub const SI_TIMER: Enum_2 = -2;
pub const SI_QUEUE: Enum_2 = -1;
pub const SI_USER: Enum_2 = 0;
pub const SI_KERNEL: Enum_2 = 0x80;

/// `si_code' values for SIGILL signal.
pub type Enum_3 = u32;
pub const ILL_ILLOPC: Enum_3 = 1;
pub const ILL_ILLOPN: Enum_3 = 2;
pub const ILL_ILLADR: Enum_3 = 3;
pub const ILL_ILLTRP: Enum_3 = 4;
pub const ILL_PRVOPC: Enum_3 = 5;
pub const ILL_PRVREG: Enum_3 = 6;
pub const ILL_COPROC: Enum_3 = 7;
pub const ILL_BADSTK: Enum_3 = 8;
pub const ILL_BADIADDR: Enum_3 = 9;

/// `si_code' values for SIGFPE signal.
pub type Enum = u32;
pub const FPE_INTDIV: Enum = 1;
pub const FPE_INTOVF: Enum = 2;
pub const FPE_FLTDIV: Enum = 3;
pub const FPE_FLTOVF: Enum = 4;
pub const FPE_FLTUND: Enum = 5;
pub const FPE_FLTRES: Enum = 6;
pub const FPE_FLTINV: Enum = 7;
pub const FPE_FLTSUB: Enum = 8;
pub const FPE_FLTUNK: Enum = 14;
pub const FPE_CONDTRAP: Enum = 15;

/// `si_code' values for SIGSEGV signal.
pub type Enum_5 = u32;
pub const SEGV_MAPERR: Enum_5 = 1;
pub const SEGV_ACCERR: Enum_5 = 2;
pub const SEGV_BNDERR: Enum_5 = 3;
pub const SEGV_PKUERR: Enum_5 = 4;
pub const SEGV_ACCADI: Enum_5 = 5;
pub const SEGV_ADIDERR: Enum_5 = 6;
pub const SEGV_ADIPERR: Enum_5 = 7;

/// `si_code' values for SIGBUS signal.
pub type Enum_4 = u32;
pub const BUS_ADRALN: Enum_4 = 1;
pub const BUS_ADRERR: Enum_4 = 2;
pub const BUS_OBJERR: Enum_4 = 3;
pub const BUS_MCEERR_AR: Enum_4 = 4;
pub const BUS_MCEERR_AO: Enum_4 = 5;

/// `si_code' values for SIGCHLD signal.
pub type Enum_6 = u32;
pub const CLD_EXITED: Enum_6 = 1;
pub const CLD_KILLED: Enum_6 = 2;
pub const CLD_DUMPED: Enum_6 = 3;
pub const CLD_TRAPPED: Enum_6 = 4;
pub const CLD_STOPPED: Enum_6 = 5;
pub const CLD_CONTINUED: Enum_6 = 6;

# Legion 7 최소 커널 체크리스트

Dec 31, 2026 · @almagest

Legion 7 16IRX9(83FD), Linux 7.3.11, initramfs 유지 기준이다. `make localmodconfig`까지 마친 이 노트북의 실제 `.config`에서 바꿀 항목 339개를, `make menuconfig` 화면에 나오는 순서대로 한 줄에 하나씩 적었다. 다 바꾸면 모듈(M)은 215개에서 161개로 줄어든다.

## 1. 소스 준비

7.3 소스는 testing 버전이라 허용 설정이 먼저 필요하다. `/etc/portage/package.accept_keywords`에 아래 한 줄을 넣는다. 이 경로가 폴더면 그 안에 새 파일을 만들어 넣는다.

```
=sys-kernel/gentoo-sources-7.3* ~amd64
```

이어서 root로 실행한다. 패키지 목록을 새로 받고, 지금 쓰는 커널의 설정을 복사해 출발점으로 삼는다. 7.3.12처럼 더 새 7.3이 나왔으면 둘째 줄과 셋째 줄의 버전을 바꾼다.

```
emerge --sync
emerge -a =sys-kernel/gentoo-sources-7.3.11-r1
eselect kernel set linux-7.3.11-gentoo-r1
cd /usr/src/linux
zcat /proc/config.gz > .config
make olddefconfig
cp .config /root/config-dist-backup
```

## 2. 자동 정리

지금 올라와 있는 모듈만 남기고 나머지를 한꺼번에 끈다. 연결하지 않은 장치의 드라이버도 함께 꺼지지만 3번에서 모두 직접 켜므로, 미리 준비할 것은 없다.

```
cd /usr/src/linux
make localmodconfig
```

- 질문이 나오면 Enter(기본값)만 누른다.
- `... config not found!` 줄은 넘어가도 된다. `nvidia`로 시작하는 것은 커널 소스에 없는 드라이버라 정상이고, `lenovo_wmi`로 시작하는 것은 3번에서 켠다.

이 노트북에서는 모듈 215개가 남았다. AMD GPU 드라이버는 여기서 모두 사라진다.

## 3. menuconfig에서 하나씩 바꾸기

`/usr/src/linux`에서 `make menuconfig`를 열고, 3-1부터 번호 순서대로 한다. 메인 화면 아래쪽의 메뉴 다섯 개와 `Virtualization`을 먼저 하고, 그다음 맨 위 `General setup`부터 내려간다. 이 순서로 하면 다른 항목에 잠겨서 안 바뀌는 것이 없다.

- `N`, `M`, `Y`: 그 항목에 커서를 놓고 누를 키다. 둘째 줄에는 무엇인지, 왜 바꾸는지를 적었다.
- `고르기`: Enter로 들어가 굵게 적힌 값에 커서를 놓고 Enter를 누른다.
- `입력`: Enter를 누르고 굵게 적힌 값으로 고친다.
- 이름 뒤에 ‘메뉴’가 붙은 줄: Enter로 들어간다. 안쪽으로 들여 쓴 줄이 그 안에 있는 항목이다. 나올 때는 Esc를 두 번 누른다.
- (선택): 효과가 거의 없어서 건너뛰어도 된다.
- 목록에 없는 항목은 그대로 둔다. 이미 그 값이거나, 화면에 없거나, `-*-`로 잠긴 항목은 넘어간다.

중간에 쉬려면 저장하고 나온다. 다시 `make menuconfig`를 열면 이어서 할 수 있다.

### 3-1. Kernel hacking

개발자용 검사와 추적 기능이다. 끄면 커널이 작아진다.

- [x] **printk and dmesg options** 메뉴
  - [x] `N` Delay each boot printk message by N milliseconds · `BOOT_PRINTK_DELAY` (선택)\
부팅 메시지 사이에 시간을 두어 읽기 쉽게 한다. 부팅 오류를 찾을 때만 쓴다
  - [x] `N` Enable dynamic printk() support · `DYNAMIC_DEBUG`\
드라이버의 디버그 메시지를 실행 중에 켜고 끈다. 버그를 추적할 때만 쓴다
  - [x] `N` Enable core function of dynamic debug support · `DYNAMIC_DEBUG_CORE` (선택)\
바로 위 기능의 뼈대다. 위를 끄면 쓰는 곳이 없다
- [x] **Compile-time checks and compiler options** 메뉴
  - [x] `고르기` Debug information → **Disable debug information** · `DEBUG_INFO_NONE`\
디버거가 읽는 정보를 커널에 넣지 않는다. 빌드가 빨라지고 디스크를 훨씬 덜 쓴다. scx 스케줄러를 쓰면 그대로 둔다
  - [x] `N` Enable full Section mismatch analysis · `DEBUG_SECTION_MISMATCH`\
커널 코드의 배치 실수를 찾는 빌드 검사다. 켜져 있으면 커널이 커진다
- [ ] **Generic Kernel Debugging Instruments** 메뉴
  - [x] `N` KGDB: kernel debugger · `KGDB`\
커널을 멈춰 놓고 들여다보는 디버거다. 커널 개발자만 쓴다
  - [ ] `N` Undefined behaviour sanity checker · `UBSAN`\
배열 범위를 넘는 접근 같은 실수를 실행 중에 잡는다. 검사 코드만큼 커널이 커진다
- [ ] **Memory Debugging** 메뉴
  - [ ] `N` Enable SLUB debugging support · `SLUB_DEBUG`\
커널 메모리 할당의 오류를 찾는 검사다. 끄면 코드가 꽤 줄어든다
  - [ ] `N` Track page owner · `PAGE_OWNER`\
어느 코드가 메모리를 가져갔는지 기록한다. 메모리 누수를 찾을 때만 쓴다
  - [ ] `N` Extend memmap on extra space for more information on page · `PAGE_EXTENSION`\
메모리 페이지마다 디버깅 정보를 덧붙인다. 위쪽에 있고, Track page owner를 꺼야 꺼진다
  - [ ] `N` Poison pages after freeing · `PAGE_POISONING`\
비운 메모리를 특정 값으로 채워 잘못 쓰는 코드를 찾는다. 부팅 옵션을 줘야 작동한다
  - [ ] `N` Warn on W+X mappings at boot · `DEBUG_WX`\
쓰기와 실행이 모두 되는 메모리가 있는지 부팅할 때 검사해 로그로 알린다. 막아 주는 기능은 아니다
  - [ ] `N` KFENCE: low-overhead sampling-based memory safety error detector · `KFENCE`\
커널이 메모리를 잘못 쓰는지 표본으로 살핀다. 버그를 제보할 때 쓰는 검사다
- [ ] `N` Debug shared IRQ handlers · `DEBUG_SHIRQ`\
드라이버가 인터럽트를 제대로 다루는지 일부러 시험한다. 드라이버 개발자용이다
- [ ] **Debug Oops, Lockups and Hangs** 메뉴
  - [ ] `N` Detect Hard Lockups · `HARDLOCKUP_DETECTOR`\
CPU가 커널 안에서 10초 넘게 멈췄는지 감시한다. 고쳐 주지는 않고, 감시하느라 배터리를 조금 쓴다
  - [ ] `N` Detect Soft Lockups · `SOFTLOCKUP_DETECTOR`\
커널이 20초 넘게 한 작업에 붙잡혀 있는지 감시한다. 위쪽에 있고, Detect Hard Lockups를 꺼야 꺼진다
- [ ] **Debug kernel data structures** 메뉴
  - [ ] `N` Debug linked list manipulation · `DEBUG_LIST`\
커널 내부 목록이 망가졌는지 자세히 검사한다. 같은 일을 하는 가벼운 검사(`LIST_HARDENED`)는 켜진 채 남는다
- [x] **RCU Debugging** 메뉴
  - [x] `N` Enable tracing for RCU · `RCU_TRACE` (선택)\
커널 내부 동기화(RCU)를 추적하는 지점이다. 아래의 Tracers를 끄면 쓸 곳이 없다
- [ ] `N` Latency measuring infrastructure · `LATENCYTOP`\
프로그램이 커널의 어느 작업을 기다리는지 보여 주는 LatencyTOP 도구용이다
- [x] `N` Tracers · `FTRACE`\
커널 함수가 언제 불렸는지 기록하는 추적 기능이다. 끄면 관련 항목 수십 개가 함께 꺼진다
- [x] `N` Remote debugging over FireWire early on boot · `PROVIDE_OHCI1394_DMA_INIT`\
FireWire 케이블로 다른 컴퓨터에서 커널을 디버깅한다. 이 노트북에는 그 포트가 없다
- [x] **x86 Debugging** 메뉴
  - [x] `N` Early printk via EHCI debug port · `EARLY_PRINTK_DBGP` (선택)\
USB 2.0 디버그 포트로 초기 부팅 로그를 내보낸다. 전용 장비가 있어야 쓴다
  - [x] `N` Early printk via the xHCI debug port · `EARLY_PRINTK_USB_XDBC` (선택)\
USB 3 포트로 같은 일을 한다. 다른 컴퓨터를 케이블로 이어 디버깅할 때만 쓴다
  - [x] `N` x86 instruction decoder selftest · `X86_DECODER_SELFTEST`\
빌드할 때 커널의 명령어 해석기를 시험한다. 빌드 시간만 늘어난다
  - [x] `N` Debug boot parameters · `DEBUG_BOOT_PARAMS` (선택)\
부트로더가 넘긴 값을 디버깅용으로 보여 준다. 평소에는 볼 일이 없다
- [x] **Kernel Testing and Coverage** 메뉴
  - [x] `N` KUnit - Enable support for unit tests · `KUNIT`\
커널 코드를 시험하는 단위 테스트다. 개발자용이다
  - [x] `N` Runtime Testing · `RUNTIME_TESTING_MENU`\
커널이 도는 중에 돌려 보는 테스트 모음이다. 개발자용이다
  - [ ] `N` Memtest · `MEMTEST`\
부팅할 때 메모리를 검사한다. 부팅 옵션 `memtest`를 주지 않으면 작동하지 않는다
- [ ] **Scheduler Debugging** 메뉴. 위쪽에 있다
  - [ ] `N` Collect scheduler statistics · `SCHEDSTATS`\
작업 배분 통계를 모은다. 튜닝할 때만 본다. Latency measuring을 꺼야 꺼진다

### 3-2. Library routines

XZ로 압축된 프로그램을 풀 때 쓰는 CPU별 필터다. 이 노트북은 x86이라 x86 필터만 있으면 된다.

- [x] `N` PowerPC BCJ filter decoder · `XZ_DEC_POWERPC` (선택)\
옛 맥과 IBM 서버의 CPU용이다
- [x] `N` ARM BCJ filter decoder · `XZ_DEC_ARM` (선택)\
소형 기기의 32비트 ARM CPU용이다
- [x] `N` ARM-Thumb BCJ filter decoder · `XZ_DEC_ARMTHUMB` (선택)\
같은 ARM CPU의 짧은 명령어용이다
- [x] `N` ARM64 BCJ filter decoder · `XZ_DEC_ARM64` (선택)\
요즘 휴대폰과 맥의 CPU용이다
- [x] `N` SPARC BCJ filter decoder · `XZ_DEC_SPARC` (선택)\
옛 Sun 서버의 CPU용이다
- [x] `N` RISC-V BCJ filter decoder · `XZ_DEC_RISCV` (선택)\
개발 보드에 많은 RISC-V CPU용이다

### 3-3. Cryptographic API

- [ ] **Crypto core or helper** 메뉴
  - [ ] `N` Enable cryptographic self-tests · `CRYPTO_SELFTESTS`\
암호 계산이 맞는지 부팅할 때 시험한다. 개발과 인증용이라 부팅만 조금 늦어진다
- [x] **Length-preserving ciphers and modes** 메뉴
  - [x] `N` LRW (Liskov Rivest Wagner) · `CRYPTO_LRW` (선택)\
디스크 암호화에 쓰던 옛 방식이다. 지금은 XTS가 대신한다
- [x] **Compression** 메뉴
  - [x] `N` 842 · `CRYPTO_842` (선택)\
IBM이 만든 압축 방식이다. IBM 서버에서 주로 쓴다
- [ ] `N` Hardware crypto devices · `CRYPTO_HW`\
암호 계산을 대신하는 별도 장치용이다. 이 노트북에는 없고, CPU에 들어 있는 AES 기능은 그대로 쓴다

### 3-4. Security options

쓰지 않는 보안 모듈을 끈다. 부팅할 때 켜지도록 지정된 것은 Landlock, Yama, BPF뿐이라 아래를 꺼도 지금 받는 보호는 줄지 않는다. Yama와 Landlock은 남긴다.

- [x] **Enable access key retention support** 메뉴
  - [x] `N` TRUSTED KEYS · `TRUSTED_KEYS`\
TPM 칩으로 잠근 암호 키를 커널이 보관한다. 디스크를 암호화하지 않으면 쓸 일이 없다
- [x] `N` Enable Intel(R) Trusted Execution Technology (Intel(R) TXT) · `INTEL_TXT`\
`tboot`이라는 별도 프로그램으로 부팅 과정을 검증하는 회사용 기능이다. 그 프로그램이 없으면 아무 일도 하지 않는다
- [x] `N` SELinux Support · `SECURITY_SELINUX`\
프로그램마다 할 수 있는 일을 규칙으로 제한한다. Fedora와 안드로이드가 쓴다. 규칙을 넣지 않으면 작동하지 않는다
- [x] `N` TOMOYO Linux Support · `SECURITY_TOMOYO`\
SELinux와 목적이 같은 다른 방식이다. 역시 규칙을 넣어야 작동한다
- [x] `N` AppArmor support · `SECURITY_APPARMOR`\
같은 목적으로 Ubuntu가 쓰는 방식이다. 직접 설정해 쓸 생각이면 그대로 둔다
- [ ] `N` Basic module for enforcing kernel lockdown · `SECURITY_LOCKDOWN_LSM`\
root도 실행 중인 커널을 고치지 못하게 막는다. 지금은 아무것도 막지 않는 상태인데, 이것을 꺼야 3-13의 모듈 서명을 끌 수 있다
- [x] `N` Integrity Policy Enforcement (IPE) · `SECURITY_IPE`\
검증된 파일만 실행하게 한다. 서버나 전용 기기용이다
- [x] `N` Integrity subsystem · `INTEGRITY`\
파일이 바뀌었는지 해시와 서명으로 검사한다. 따로 규칙을 넣어야 의미가 있다
- [x] **Kernel hardening options → Memory initialization** 메뉴
  - [x] `Y` Enable register zeroing on function exit · `ZERO_CALL_USED_REGS`\
함수가 끝날 때 CPU 레지스터에 남은 값을 지워 정보가 새는 것을 줄인다. 성능 영향은 대부분 1% 미만이다

### 3-5. File systems

btrfs, VFAT, FUSE는 남긴다.

- [x] `N` Validate filesystem parameter description · `VALIDATE_FS_PARSER` (선택)\
파일 시스템 드라이버의 옵션 표를 검사한다. 드라이버 개발자용이다
- [ ] `N` The Extended 4 (ext4) filesystem · `EXT4_FS`\
리눅스에서 가장 흔한 파일 시스템이다. 이 노트북은 btrfs를 쓴다. ext4 외장 디스크를 쓰면 그대로 둔다
- [x] `N` XFS filesystem support · `XFS_FS`\
대용량 서버에서 많이 쓰는 파일 시스템이다. 쓰지 않는다
- [x] `N` File system based Direct Access (DAX) support · `FS_DAX`\
메모리처럼 동작하는 서버용 저장장치에서 캐시를 건너뛴다. 일반 SSD에는 해당하지 않는다
- [ ] `N` FS Encryption (Per-file encryption) · `FS_ENCRYPTION`\
폴더 단위 암호화다. ext4와 F2FS용이고 btrfs는 지원하지 않는다
- [x] `N` FS Verity (read-only file-based authenticity protection) · `FS_VERITY`\
파일이 바뀌지 않았는지 검증한다. 따로 지정한 파일에만 적용되므로, 지정한 적이 없으면 쓰이지 않는다
- [x] `N` Kernel automounter support (supports v3, v4 and v5) · `AUTOFS_FS`\
원격 폴더를 필요할 때 자동으로 연결한다. autofs를 설정해 쓸 때만 필요하다
- [x] **DOS/FAT/EXFAT/NT Filesystems** 메뉴
  - [x] `M` exFAT filesystem support · `EXFAT_FS`\
USB 메모리와 SD 카드에 흔한 파일 시스템이다. 꽂았을 때 읽으려면 필요하다
- [x] **Pseudo filesystems** 메뉴
  - [x] `N` /proc/kcore support · `PROC_KCORE`\
실행 중인 커널의 메모리를 디버거로 들여다보는 파일이다. 개발자용이다
  - [x] `N` Tmpfs quota support · `TMPFS_QUOTA`\
임시 폴더(tmpfs)의 용량을 사용자별로 제한한다. 혼자 쓰는 노트북에는 필요 없다
- [x] `N` Quota support · `QUOTA`\
디스크 용량을 사용자별로 제한한다. btrfs는 자체 기능을 쓴다. 위쪽에 있고, Tmpfs quota를 꺼야 꺼진다
- [ ] `N` Network File Systems · `NETWORK_FILESYSTEMS`\
다른 컴퓨터의 폴더를 연결하는 기능(NFS, SMB)이다. NAS 공유 폴더를 쓰면 그대로 둔다
- [ ] `N` UTF-8 normalization and casefolding support · `UNICODE` (선택)\
대소문자를 구분하지 않는 폴더를 만들 때 쓴다. btrfs는 지원하지 않는다

### 3-6. Virtualization

- [ ] `N` Virtualization · `VIRTUALIZATION`\
이 노트북에서 다른 운영체제를 가상머신으로 돌리는 기능(KVM)이다. 메인 화면에 있다. QEMU 가상머신을 쓰면 그대로 둔다

### 3-7. General setup

- [x] `입력` Local version - append to kernel release → **-almagentoo** · `LOCALVERSION`\
커널 이름 뒤에 붙는 꼬리표다. dist-bin 커널과 이름이 섞이지 않게 한다
- [x] `N` General notification queue · `WATCH_QUEUE` (선택)\
암호 키나 장치가 바뀌었다고 프로그램에 알리는 통로다. 쓰는 프로그램이 거의 없다
- [x] `N` Auditing support · `AUDIT`\
누가 무엇을 했는지 보안 기록을 남긴다. SELinux나 서버 감사용이다
- [ ] **Timers subsystem** 메뉴
  - [ ] `고르기` Timer tick handling → **Idle dynticks system (tickless idle)** · `NO_HZ_IDLE`\
CPU가 쉬는 동안 타이머를 멈춰 전력을 아낀다. 지금 값(Full dynticks system)은 부팅 옵션을 줘야 의미가 있고, 그냥 두면 부담만 조금 늘어난다. Periodic timer ticks를 고르면 쉴 때도 CPU를 계속 깨운다
  - [ ] `Y` High Resolution Timer Support · `HIGH_RES_TIMERS`\
프로그램이 1ms보다 짧게 쉬는 시간을 정확히 지키게 한다. 원래 켜져 있는 항목이라 끄지만 않으면 된다
  - [x] `N` Enable auxiliary POSIX clocks · `POSIX_AUX_CLOCKS` (선택)\
시스템 시계와 따로 가는 보조 시계다. 산업용 시간 동기화에 쓴다
- [x] **BPF subsystem** 메뉴
  - [x] `N` Preload BPF file system with kernel specific program and map iterators · `BPF_PRELOAD`\
커널 내부 목록을 보여 주는 디버깅용 BPF 프로그램을 미리 넣어 둔다. 없어도 BPF는 그대로 쓸 수 있다
- [x] `고르기` Preemption Model → **Preemptible Kernel (Low-Latency Desktop)** · `PREEMPT`\
커널이 일하는 중에도 급한 작업이 끼어들 수 있게 한다. 입력과 화면이 더 빨리 반응한다. 지금은 Scheduler controlled다
- [x] `N` Core Scheduling for SMT · `SCHED_CORE`\
한 코어의 두 스레드를 서로 믿는 작업끼리만 쓰게 하는 보안 기능이다. 따로 설정해야 작동하고 주로 서버가 쓴다
- [ ] **CPU/Task time and stats accounting** 메뉴
  - [x] `고르기` Cputime accounting → **Simple tick based cputime accounting** · `TICK_CPU_ACCOUNTING`\
CPU 사용 시간을 세는 가장 가벼운 방식이다. 지금 값은 위에서 끈 Full dynticks용이다
  - [x] `N` Fine granularity task level IRQ time accounting · `IRQ_TIME_ACCOUNTING`\
인터럽트에 쓴 시간을 따로 정밀하게 잰다. 잴 때마다 부담이 조금 생긴다
  - [x] `N` BSD Process Accounting (DEPRECATED) · `BSD_PROCESS_ACCT`\
끝난 프로그램마다 사용 기록을 파일로 남기는 옛 기능이다. 곧 없어질 기능으로 표시돼 있다
  - [ ] `N` Export task/process statistics through netlink · `TASKSTATS`\
프로그램별 상세 통계를 내보낸다. `iotop`처럼 프로그램별 디스크 사용량을 보는 도구를 쓰면 그대로 둔다
  - [x] `N` Pressure stall information tracking · `PSI`\
CPU, 메모리, 디스크가 얼마나 밀리는지 잰다. systemd-oomd 같은 도구가 쓰는데, 이 노트북은 OpenRC를 쓴다
- [x] `N` Printk indexing debugfs interface · `PRINTK_INDEX`\
커널 메시지 문구의 목록을 디버깅용으로 보여 준다
- [x] **Scheduler features** 메뉴
  - [x] `N` Enable utilization clamping for RT/FAIR tasks · `UCLAMP_TASK`\
작업마다 CPU 성능의 위아래 한계를 정한다. 주로 안드로이드 휴대폰이 쓴다
- [x] `N` Cache aware load balance · `SCHED_CACHE`\
캐시가 여러 개로 나뉜 CPU에서 같은 프로그램을 한쪽에 모은다. 이 CPU는 L3 캐시가 하나라 이득이 없다
- [x] **Control Group support** 메뉴. 메뉴 자체는 켜 둔다
  - [x] `N` Memory controller · `MEMCG`\
프로그램 묶음마다 메모리 사용량을 제한한다. Docker를 쓰면 그대로 둔다
  - [x] `N` IO controller · `BLK_CGROUP`\
프로그램 묶음마다 디스크 속도를 제한한다. Docker를 쓰면 그대로 둔다
  - [x] `N` RDMA controller · `CGROUP_RDMA`\
서버용 초고속 네트워크(RDMA)의 사용량을 제한한다. 그런 장치가 없다
  - [x] `N` Device memory controller (DMEM) · `CGROUP_DMEM`\
그래픽 메모리 같은 장치 메모리를 제한한다. 따로 설정해야 쓰인다
  - [x] `N` HugeTLB controller · `CGROUP_HUGETLB`\
큰 메모리 페이지의 사용량을 제한한다. 서버용이다
  - [x] `N` Perf controller · `CGROUP_PERF`\
프로그램 묶음별로 성능을 잰다. 개발자용이다
  - [x] `N` Misc resource controller · `CGROUP_MISC`\
그 밖의 자원을 제한한다. 암호화된 가상머신을 돌리는 서버용이다
- [ ] `N` Boot config support · `BOOT_CONFIG`\
긴 부팅 옵션을 initramfs 뒤에 파일로 붙이는 기능이다. 보통의 부팅 옵션만 쓰면 필요 없다
- [x] **Configure standard kernel features (expert users)** 메뉴
  - [x] `N` Enable PC-Speaker support · `PCSPKR_PLATFORM`\
메인보드의 삑 소리 스피커다. 일반 스피커와는 상관없다
- [ ] `N` Include all symbols in kallsyms · `KALLSYMS_ALL`\
디버깅용으로 변수 이름까지 모두 넣는다. 오류 기록에 필요한 함수 이름은 꺼도 남는다
- [x] `N` Profiling support · `PROFILING`\
성능 분석 도구가 쓰는 확장 기능이다. 개발자용이다
- [x] **Live Update and Kexec HandOver** 메뉴
  - [x] `N` kexec handover · `KEXEC_HANDOVER`\
재부팅을 거치지 않고 커널을 바꿀 때 상태를 넘겨준다. 서버용이다
- [x] **Kexec and crash features** 메뉴. 바로 위에 있다
  - [x] `N` Enable kexec system call · `KEXEC`\
BIOS를 거치지 않고 다른 커널로 바로 넘어간다. 보통의 재부팅만 쓰면 필요 없다
  - [x] `N` Enable kexec file based system call · `KEXEC_FILE`\
바로 위 기능의 새 방식이다. 이유도 같다

### 3-8. Processor type and features

- [ ] `N` Enable MSI and MSI-x delivery by posted interrupts · `X86_POSTED_MSI` (선택)\
장치가 보내는 인터럽트를 묶어서 처리한다. 부팅 옵션을 따로 줘야 작동한다
- [x] `N` Enable MPS table · `X86_MPPARSE` (선택)\
ACPI가 제대로 없던 옛 PC의 CPU 목록을 읽는다. 요즘 PC는 쓰지 않는다
- [x] `N` x86 CPU resource control support · `X86_CPU_RESCTRL`\
CPU 캐시와 메모리 속도를 프로그램별로 나눈다. 서버용 기능이다
- [ ] `N` Flexible Return and Event Delivery · `X86_FRED` (선택)\
새 인텔 CPU의 빠른 인터럽트 처리 방식이다. i9-14900HX에는 없는 기능이다
- [x] `N` Support for extended (non-PC) x86 platforms · `X86_EXTENDED_PLATFORM`\
일반 PC가 아닌 특수 장비와 대형 서버용이다
- [x] `N` AMD ACPI2Platform devices support · `X86_AMD_PLATFORM_DEVICE`\
AMD 노트북의 내부 장치용이다. 이 노트북은 인텔이다
- [x] `N` Linux guest support · `HYPERVISOR_GUEST`\
리눅스가 가상머신 안에서 돌 때 쓴다. 실제 노트북에서는 필요 없다
- [x] `Y` Build and optimize for local/native CPU · `X86_NATIVE_CPU`\
이 CPU에 맞춰 컴파일한다. 대신 이 커널을 다른 컴퓨터로 옮기면 제대로 안 돌 수 있다
- [x] `Y` Supported processor vendors · `PROCESSOR_SELECT`\
지원할 CPU 회사를 직접 고르게 해 준다. 켜면 들어갈 수 있는 메뉴가 된다
- [x] **Supported processor vendors** 메뉴. Intel만 남긴다
  - [x] `N` Support Hygon processors · `CPU_SUP_HYGON`\
중국 Hygon CPU용이다
  - [x] `N` Support AMD processors · `CPU_SUP_AMD`\
AMD CPU용이다. 위쪽에 있고, Hygon을 꺼야 꺼진다
  - [x] `N` Support Centaur processors · `CPU_SUP_CENTAUR`\
옛 VIA CPU용이다
  - [x] `N` Support Zhaoxin processors · `CPU_SUP_ZHAOXIN`\
중국 Zhaoxin CPU용이다
- [x] `N` Enable Maximum number of SMP Processors and NUMA Nodes · `MAXSMP`\
CPU를 8,192개까지 지원하는 대형 서버 설정이다. 끄면 아래에서 개수를 직접 정할 수 있다
- [x] `입력` Maximum number of CPUs → **32** · `NR_CPUS`\
지원할 CPU 수를 i9-14900HX의 스레드 수에 맞춘다. 그만큼 메모리를 덜 쓴다
- [x] `N` Reroute for broken boot IRQs · `X86_REROUTE_FOR_BROKEN_BOOT_IRQS` (선택)\
옛 서버 칩셋의 잘못된 인터럽트를 피하는 우회책이다
- [x] `N` Support for deprecated /dev/mcelog character device · `X86_MCELOG_LEGACY`\
하드웨어 오류를 읽던 옛 방식이다. 지금은 `rasdaemon`이 대신한다
- [x] `N` AMD MCE features · `X86_MCE_AMD`\
AMD CPU의 하드웨어 오류 보고용이다
- [x] `N` Enable statistic for Change Page Attribute · `X86_CPA_STATISTICS`\
메모리 속성을 얼마나 바꿨는지 세는 통계다. 커널 개발자용이다
- [x] `N` NUMA Memory Allocation and Scheduler Support · `NUMA`\
CPU가 여러 개 꽂힌 서버에서 메모리를 가까운 쪽에 배치한다. 이 노트북은 CPU가 하나라 이득이 없다
- [ ] `N` Check for low memory corruption · `X86_CHECK_BIOS_CORRUPTION`\
BIOS가 메모리를 망가뜨리는지 검사한다. 부팅 옵션을 줘야 작동한다
- [x] `N` MTRR cleanup support · `MTRR_SANITIZER` (선택)\
옛 그래픽 드라이버를 위해 메모리 캐시 설정을 다시 짠다. 요즘 드라이버는 PAT을 쓴다
- [x] `N` Software Guard eXtensions (SGX) · `X86_SGX`\
비밀 값을 격리된 메모리에 넣는 CPU 기능이다. 요즘 일반용 인텔 CPU에서는 빠졌다
- [x] `N` EFI mixed-mode support · `EFI_MIXED`\
32비트 펌웨어를 쓰는 옛 태블릿에서 64비트 커널을 부팅할 때 쓴다. 이 노트북은 64비트 펌웨어다
- [x] `고르기` Timer frequency → **1000 HZ** · `HZ_1000`\
커널이 작업을 점검하는 주기를 1초에 300번에서 1000번으로 늘린다. 반응이 빨라지고 배터리는 조금 더 쓴다
- [x] `N` Split Lock Detect and Bus Lock Detect support · `X86_BUS_LOCK_DETECT`\
메모리를 느리게 만드는 동작(split lock)을 찾아 그 프로그램을 일부러 늦춘다. 일부 게임이 여기에 걸린다

### 3-9. Mitigations for CPU vulnerabilities

- [x] `N` Mitigate RSB underflow with call depth tracking · `MITIGATION_CALL_DEPTH_TRACKING`\
인텔 Skylake 세대의 보안 결함을 막는 코드다. 이 CPU에는 해당하지 않고 자리만 차지한다. 이 메뉴의 나머지는 그대로 둔다

### 3-10. Power management and ACPI options

- [x] `N` Hibernation (aka ‘suspend to disk’) · `HIBERNATION`\
메모리 내용을 디스크에 저장하고 전원을 완전히 끈다. 덮개를 닫을 때의 일반 절전과는 다르다. 최대 절전을 쓰면 그대로 둔다
- [x] `N` Power Management Debug Support · `PM_DEBUG`\
절전 문제를 찾는 디버깅 기능이다. 평소에는 필요 없다
- [x] **ACPI (Advanced Configuration and Power Interface) Support** 메뉴
  - [x] `N` ACPI Serial Port Console Redirection Support · `ACPI_SPCR_TABLE` (선택)\
펌웨어가 알려 주는 시리얼 콘솔 설정을 읽는다. 서버용이다
  - [x] `N` Debug Statements · `ACPI_DEBUG`\
ACPI 동작을 자세히 기록하는 디버깅 기능이다. 커널이 약 50KB 커진다
  - [x] `N` Memory Hotplug · `ACPI_HOTPLUG_MEMORY`\
전원을 켠 채 메모리를 끼우고 빼는 서버용 기능이다
  - [x] `N` ACPI Platform Error Interface (APEI) · `ACPI_APEI`\
펌웨어가 하드웨어 오류를 운영체제에 알리는 통로다. 주로 서버가 쓴다
  - [x] `N` PMIC (Power Management Integrated Circuit) operation region support · `PMIC_OPREGION`\
옛 인텔 태블릿의 전원 칩을 다룬다
- [x] **CPU Frequency scaling** 메뉴. 이 CPU의 속도를 맡는 Intel P state control은 남긴다
  - [x] `N` CPU frequency transition statistics · `CPU_FREQ_STAT`\
CPU가 각 속도에 얼마나 머물렀는지 통계를 남긴다. 볼 일이 없으면 끈다
  - [x] `N` ‘userspace’ governor for userspace frequency scaling · `CPU_FREQ_GOV_USERSPACE`\
CPU 속도를 사용자가 직접 정하는 방식이다. 쓰지 않는다
  - [x] `N` ‘ondemand’ cpufreq policy governor · `CPU_FREQ_GOV_ONDEMAND`\
사용량을 보고 속도를 바꾸던 옛 방식이다. 지금은 Intel P-State가 맡는다
  - [x] `N` ‘conservative’ cpufreq governor · `CPU_FREQ_GOV_CONSERVATIVE`\
ondemand를 배터리용으로 바꾼 옛 방식이다. 이유는 같다
  - [x] `N` AMD Processor P-State driver · `X86_AMD_PSTATE`\
AMD CPU의 속도를 조절하는 드라이버다

### 3-11. Binary Emulations

- [x] `N` x32 ABI for 64-bit mode · `X86_X32_ABI`\
64비트 CPU에서 주소만 32비트로 줄여 쓰는 드문 방식이다. 32비트 게임에 필요한 IA32 Emulation과는 다른 것이니, 그쪽은 남긴다

### 3-12. General architecture-dependent options

- [ ] `N` Kprobes · `KPROBES`\
실행 중인 커널의 아무 곳에나 검사 코드를 끼워 넣는다. 추적 도구와 개발자용이다

### 3-13. Enable loadable module support

- [ ] `N` Module signature verification · `MODULE_SIG`\
모듈이 믿을 만한 곳에서 왔는지 서명으로 확인한다. 직접 빌드하면 서명도 직접 하는 셈이라 이득이 작다

### 3-14. Enable the block layer

- [x] `N` Block layer data integrity support · `BLK_DEV_INTEGRITY`\
데이터와 함께 검사용 정보를 저장하는 서버용 디스크 기능이다. 일반 SSD에는 없다
- [x] `N` Zoned block device support · `BLK_DEV_ZONED`\
구역 단위로만 쓰는 특수 디스크용이다. 일반 SSD에는 해당하지 않는다
- [x] `N` Block layer debugging information in debugfs · `BLK_DEBUG_FS`\
디스크 처리 과정을 디버깅용으로 보여 준다. 커널 개발자용이다
- [x] `N` Logic for interfacing with Opal enabled SEDs · `BLK_SED_OPAL`\
스스로 암호화하는 디스크(Opal)를 리눅스에서 잠그고 푼다. 따로 설정한 적이 없으면 쓰이지 않는다
- [ ] `N` Enable inline encryption support in block layer · `BLK_INLINE_ENCRYPTION`\
저장장치가 암호화를 대신하는 기능이다. 주로 휴대폰에 있다
- [ ] **Partition Types** 메뉴. 다른 운영체제가 나눈 디스크를 읽는 기능이다. PC BIOS (MSDOS)와 EFI GUID는 남긴다
  - [x] `N` AIX basic partition table support · `AIX_PARTITION`\
IBM AIX 서버의 디스크
  - [x] `N` Alpha OSF partition support · `OSF_PARTITION`\
옛 DEC Alpha 컴퓨터의 디스크
  - [x] `N` Macintosh partition map support · `MAC_PARTITION`\
인텔 CPU 이전의 옛 맥이 쓰던 디스크
  - [x] `N` BSD disklabel (FreeBSD partition tables) support · `BSD_DISKLABEL`\
FreeBSD의 옛 디스크 형식
  - [x] `N` Minix subpartition support · `MINIX_SUBPARTITION`\
교육용 운영체제 Minix의 디스크
  - [x] `N` Solaris (x86) partition table support · `SOLARIS_X86_PARTITION`\
PC용 Solaris의 디스크
  - [x] `N` Unixware slices support · `UNIXWARE_DISKLABEL`\
옛 유닉스인 UnixWare의 디스크
  - [ ] `N` Windows Logical Disk Manager (Dynamic Disk) support · `LDM_PARTITION`\
윈도우의 동적 디스크. 보통의 윈도우 디스크는 여기에 해당하지 않는다
  - [x] `N` SGI partition support · `SGI_PARTITION`\
옛 SGI 워크스테이션의 디스크
  - [x] `N` Sun partition tables support · `SUN_PARTITION`\
옛 Sun 워크스테이션의 디스크
- [x] **IO Schedulers** 메뉴. 디스크 작업의 순서를 정하는 방식이다. 빠른 NVMe SSD는 기본으로 쓰지 않는다
  - [x] `N` Kyber I/O scheduler · `MQ_IOSCHED_KYBER`\
지연 시간 목표에 맞춰 작업 수를 조절하는 방식이다. 쓰지 않는다
  - [x] `N` BFQ I/O scheduler · `IOSCHED_BFQ`\
느린 하드디스크에서 반응을 살리는 방식이다. 빠른 SSD에서는 부담이 더 크다

### 3-15. Memory Management options

- [x] `N` Free page reporting · `PAGE_REPORTING` (선택)\
가상머신이 남는 메모리를 바깥 컴퓨터에 돌려줄 때 쓴다. 실제 노트북에는 필요 없다
- [x] `N` Enable KSM for page merging · `KSM`\
내용이 같은 메모리를 합쳐 아낀다. 가상머신 서버용이고, 합칠 곳을 찾느라 CPU를 쓴다
- [x] `N` Enable recovery from hardware memory errors · `MEMORY_FAILURE`\
고장 난 메모리 부분만 빼고 계속 돌게 한다. 보통 ECC 메모리가 있는 서버용이다
- [x] `N` Contiguous Memory Allocator · `CMA` (선택)\
이어진 큰 메모리를 미리 확보한다. 주로 휴대폰과 소형 보드용이다
- [x] `N` Enable idle page tracking · `IDLE_PAGE_TRACKING`\
한동안 안 쓴 메모리를 골라내는 통계 기능이다. 서버 튜닝용이다
- [x] **Data Access Monitoring** 메뉴
  - [x] `N` DAMON: Data Access Monitoring Framework · `DAMON`\
메모리의 각 부분을 얼마나 자주 쓰는지 살핀다. 서버 튜닝용이다

### 3-16. Networking support

- [ ] **Networking options** 메뉴
  - [x] `N` PSP Security Protocol support · `INET_PSP`\
구글이 만든 데이터센터용 네트워크 암호화다. 이를 지원하는 서버용 랜카드가 있어야 쓴다
  - [ ] `N` Transformation user configuration interface · `XFRM_USER`\
IPsec 방식 VPN을 설정하는 통로다. 이 방식의 VPN을 쓰지 않으면 필요 없다
  - [x] `N` XDP sockets · `XDP_SOCKETS`\
패킷을 아주 빠르게 처리하는 서버 프로그램용이다
  - [x] `N` IP: equal cost multipath · `IP_ROUTE_MULTIPATH`\
한 목적지로 가는 길을 여러 개 두고 나눠 보낸다. 공유기용 기능이다
  - [x] `N` IP: multicast routing · `IP_MROUTE`\
멀티캐스트를 다른 네트워크로 넘겨준다. 공유기용 기능이다
  - [x] `N` TCP: Authentication Option (RFC5925) · `TCP_AO`\
통신사 라우터끼리 서로를 확인하는 방식이다
  - [x] `N` TCP: MD5 Signature Option support (RFC2385) · `TCP_MD5SIG`\
같은 용도의 옛 방식이다
  - [x] **The IPv6 protocol** 메뉴. IPv6 자체는 켜 둔다
    - [x] `N` IPv6: Mobility · `IPV6_MIP6`\
옮겨 다녀도 같은 주소를 쓰게 하는 규격이다. 실제로는 거의 쓰이지 않는다
    - [x] `N` IPv6: multicast routing · `IPV6_MROUTE`\
IPv6 멀티캐스트를 넘겨준다. 공유기용 기능이다
    - [x] `N` IPv6: Segment Routing Header encapsulation support · `IPV6_SEG6_LWTUNNEL`\
패킷이 지나갈 길을 미리 정해 보낸다(SRv6). 통신사용이다
    - [x] `N` IPv6: Segment Routing HMAC support · `IPV6_SEG6_HMAC`\
위 SRv6 패킷의 서명을 검사한다
    - [x] `N` IPv6: RPL Source Routing Header support · `IPV6_RPL_LWTUNNEL`\
전력을 아껴야 하는 센서 네트워크용이다
    - [x] `N` IPv6: IOAM Pre-allocated Trace insertion support · `IPV6_IOAM6_LWTUNNEL`\
패킷이 지나온 길을 기록한다. 통신사용이다
  - [x] `N` NetLabel subsystem support · `NETLABEL`\
패킷에 보안 등급을 붙인다. 등급을 나눠 관리하는 기관용이다
  - [x] `N` MPTCP: Multipath TCP · `MPTCP`\
Wi-Fi와 LTE를 한 연결로 묶는다. 서버와 프로그램이 모두 지원해야 쓸 수 있다
  - [x] `N` Security Marking · `NETWORK_SECMARK`\
SELinux가 패킷에 붙이는 보안 표시다. SELinux를 껐으니 필요 없다
  - [x] `N` Timestamping in PHY devices · `NETWORK_PHY_TIMESTAMPING`\
랜 칩이 패킷 시각을 정밀하게 기록한다. 켜져 있으면 송수신에 부담이 조금 생긴다
  - [ ] **Network packet filtering framework (Netfilter) → Core Netfilter Configuration** 메뉴. 방화벽에 쓴다. 규칙은 7번에서 넣는다
    - [x] `M` Netfilter connection tracking support · `NF_CONNTRACK`\
지나간 연결을 기억한다. 내가 시작한 연결의 답만 들여보내려면 필요하다
    - [ ] `N` SCTP protocol connection tracking support · `NF_CT_PROTO_SCTP` (선택)\
통신사 장비가 쓰는 SCTP 연결을 기억한다. 쓰지 않는다
    - [x] `M` Netfilter nf\_tables support · `NF_TABLES`\
새 방화벽인 nftables의 본체다
    - [x] `Y` Netfilter nf\_tables mixed IPv4/IPv6 tables support · `NF_TABLES_INET`\
IPv4와 IPv6 규칙을 한 번에 적게 해 준다
    - [x] `M` Netfilter nf\_tables conntrack module · `NFT_CT`\
규칙에서 연결 상태를 조건으로 쓰게 해 준다
    - [ ] `N` Netfilter Xtables support (required for ip\_tables) · `NETFILTER_XTABLES`\
옛 방화벽인 iptables용이다. Docker, ufw, ExpressVPN 공식 앱 중 하나라도 쓰면 그대로 둔다
  - [x] **QoS and/or fair queueing** 메뉴. 메뉴 자체와 fq\_codel은 남긴다
    - [x] `N` Control Group Classifier · `NET_CLS_CGROUP`\
프로그램 묶음별로 네트워크 속도를 나눈다. 서버용이다
    - [x] `N` Extended Matches · `NET_EMATCH`\
패킷을 세밀하게 분류하는 조건이다. 속도 제한을 직접 설정할 때만 쓴다
    - [x] `N` Actions · `NET_CLS_ACT`\
분류한 패킷을 버리거나 바꾸는 동작이다. 이것도 직접 설정할 때만 쓴다
  - [x] `N` Data Center Bridging support · `DCB`\
데이터센터용 랜카드 기능이다
  - [x] `N` MultiProtocol Label Switching · `MPLS`\
통신사 라우터가 쓰는 전송 방식이다
  - [x] `N` Switch (and switch-ish) device support · `NET_SWITCHDEV`\
네트워크 스위치 장비용이다
  - [x] `N` L3 Master device support · `NET_L3_MASTER_DEV`\
길 찾기 표를 여러 개로 나눈다(VRF). 라우터용이다
  - [x] `N` Qualcomm IPC Router support · `QRTR`\
퀄컴 칩과 대화하는 통로다. 이 노트북의 Wi-Fi는 Realtek이다
  - [x] `N` NCSI interface support · `NET_NCSI`\
서버의 관리 칩이 랜카드를 함께 쓰게 한다
  - [x] `N` Network priority cgroup · `CGROUP_NET_PRIO`\
프로그램 묶음별로 네트워크 우선순위를 준다. 서버용이다
  - [x] `N` Network classid cgroup · `CGROUP_NET_CLASSID` (선택)\
위에서 끈 Control Group Classifier가 쓰는 표시다. ExpressVPN 공식 앱을 쓰면 4-2에서 다시 켠다
  - [x] `N` enable BPF STREAM\_PARSER · `BPF_STREAM_PARSER` (선택)\
서버 프로그램이 받은 데이터를 커널 안에서 나눠 처리하게 한다
- [x] `N` CAN bus subsystem support · `CAN`\
자동차와 공장 기계가 쓰는 통신 규격이다
- [x] **Bluetooth subsystem support** 메뉴
  - [x] `M` HIDP protocol support · `BT_HIDP`\
블루투스 키보드와 마우스에 필요하다
  - [x] **Bluetooth device drivers** 메뉴. 이 노트북의 블루투스 칩은 Realtek이니 Realtek protocol support는 남긴다
    - [x] `N` Broadcom protocol support · `BT_HCIBTUSB_BCM`\
Broadcom 칩용이다
    - [x] `N` MediaTek protocol support · `BT_HCIBTUSB_MTK`\
MediaTek 칩용이다
    - [x] `N` Intel HCI PCIe driver · `BT_INTEL_PCIE`\
인텔 칩용이다
- [x] `N` MCTP core protocol support · `MCTP`\
서버의 관리 칩과 장치가 대화하는 규격이다
- [x] **Wireless** 메뉴
  - [x] `N` enable powersave by default · `CFG80211_DEFAULT_PS`\
Wi-Fi 칩을 틈틈이 쉬게 하는 절전 기본값이다. 끄면 지연이 튀는 일이 줄고 배터리는 조금 더 쓴다
  - [x] `N` cfg80211 DebugFS entries · `CFG80211_DEBUGFS`\
Wi-Fi 내부 상태를 디버깅용으로 보여 준다
  - [x] `N` Enable mac80211 mesh networking support · `MAC80211_MESH`\
기기끼리 그물처럼 직접 연결하는 방식이다. 집의 메시 공유기에 접속하는 데는 필요 없다
- [x] `N` Network light weight tunnels · `LWTUNNEL`\
위에서 끈 MPLS와 SRv6 같은 터널의 공통 기반이다

### 3-17. Device Drivers

이 노트북에 없는 장치는 끄고, 나중에 꽂을 장치는 켠다.

- [ ] **PCI support** 메뉴
  - [x] `N` PCI Stub driver · `PCI_STUB`\
장치를 가상머신에 통째로 넘기려고 붙잡아 둔다. 그렇게 쓰지 않으면 필요 없다
  - [x] `N` PCI TSM: Device security protocol support · `PCI_TSM`\
암호화된 가상머신에 장치를 안전하게 붙이는 서버용 기능이다
  - [x] `N` PCI IOV support · `PCI_IOV`\
장치 하나를 여러 가상머신에 나눠 준다(SR-IOV). 서버용이다
  - [x] `N` Native PCIe Enclosure Management · `PCI_NPEM` (선택)\
서버 저장장치 선반의 LED를 조종한다
  - [x] `N` TLP Processing Hints · `PCIE_TPH` (선택)\
서버용 장치가 CPU 캐시를 잘 쓰도록 힌트를 준다
  - [x] **Support for PCI Hotplug** 메뉴. ACPI 항목은 Thunderbolt 장치에 필요하니 남긴다
    - [x] `N` Marvell OCTEON PCI Hotplug driver · `HOTPLUG_PCI_OCTEONEP`\
Marvell의 서버용 가속 카드용이다
    - [x] `N` SHPC PCI Hotplug driver · `HOTPLUG_PCI_SHPC`\
옛 서버의 PCI 슬롯용이다
- [x] `N` PCCard (PCMCIA/CardBus) support · `PCCARD`\
옛 노트북의 카드 슬롯(PCMCIA)용이다
- [x] **Firmware Drivers → EFI (Extensible Firmware Interface) Support** 메뉴
  - [x] `N` EFI Runtime Configuration Interface Table Version 2 Support · `EFI_RCI2_TABLE`\
Dell 서버의 BIOS 설정을 읽는다
  - [x] `N` EFI Confidential Computing Secret Area Support · `EFI_COCO_SECRET`\
암호화된 가상머신이 비밀 값을 넘겨받을 때 쓴다
  - [x] `N` Expose OVMF firmware debug log via sysfs · `OVMF_DEBUG_LOG`\
가상머신 펌웨어의 로그를 보여 준다
- [x] `N` Memory Technology Device (MTD) support · `MTD`\
기판에 붙은 플래시 칩을 직접 다룬다. 공유기 같은 소형 기기용이다
- [x] **NVME Support** 메뉴. NVM Express block device는 이 노트북의 SSD용이니 남긴다
  - [x] `N` NVMe multipath support · `NVME_MULTIPATH`\
서버 저장장치에 가는 길을 여러 개 둔다. 노트북 SSD는 길이 하나다
  - [x] `N` NVMe over Fabrics In-Band Authentication in host side · `NVME_HOST_AUTH`\
네트워크로 연결한 NVMe 저장장치의 인증용이다
- [x] **Misc devices** 메뉴
  - [x] `Y` NT synchronization primitive emulation · `NTSYNC`\
윈도우 게임이 쓰는 동기화 방식을 커널이 직접 처리한다. Proton이 쓰며 게임에 따라 더 부드러워진다. M이면 부팅할 때마다 따로 올려야 한다
  - [x] `N` Intel HDCP2.2 services of ME Interface · `INTEL_MEI_HDCP`\
보호된 영상을 외부 화면으로 보낼 때 쓰는 인증이다. 리눅스에서는 거의 쓰이지 않는다
  - [x] `N` Intel PXP services of ME Interface · `INTEL_MEI_PXP`\
인텔 내장 그래픽의 보호된 영상 기능이다. 이것도 리눅스에서는 거의 쓰이지 않는다
  - [x] `N` pvpanic device support · `PVPANIC`\
가상머신이 멈췄다고 바깥 컴퓨터에 알리는 장치다
- [x] **SCSI device support** 메뉴. SCSI disk support는 USB 메모리에 필요하니 남긴다
  - [x] `N` SCSI CDROM support · `BLK_DEV_SR`\
CD와 DVD 드라이브용이다. USB CD나 DVD 드라이브를 쓰면 그대로 둔다
  - [x] `N` SCSI low-level drivers · `SCSI_LOWLEVEL`\
서버용 SCSI 카드의 드라이버 모음이다
  - [x] `N` SCSI Device Handlers · `SCSI_DH`\
서버 저장장치로 가는 여러 길을 관리한다
- [x] `N` Serial ATA and Parallel ATA drivers (libata) · `ATA`\
SATA 디스크용이다. 이 노트북의 SSD 두 개는 모두 NVMe다
- [x] `N` Multiple devices driver support (RAID and LVM) · `MD`\
디스크를 묶는 RAID와 LVM, 디스크 암호화(LUKS)에 쓴다. `lsblk`에 `lvm`, `crypt`, `raid`가 보이면 반드시 그대로 둔다
- [x] `N` Fusion MPT device support · `FUSION`\
서버용 저장장치 카드용이다
- [x] `N` Macintosh device drivers · `MACINTOSH_DRIVERS`\
애플 컴퓨터용이다
- [ ] **Network device support** 메뉴
  - [x] `N` Fibre Channel driver support · `NET_FC`\
서버와 저장장치를 잇는 전용 네트워크용이다
  - [x] `N` BPF-programmable network device · `NETKIT`\
컨테이너 서버가 쓰는 가상 랜카드다
  - [x] `N` Ethernet driver support · `ETHERNET`\
내장 랜 포트용 드라이버 모음이다. 이 노트북에는 랜 포트가 없다. USB 랜카드는 아래에서 따로 켠다
  - [x] **USB Network Adapters** 메뉴
    - [x] `M` Realtek RTL8152/RTL8153 Based USB Ethernet Adapters · `USB_RTL8152`\
가장 흔한 USB 랜카드 칩용이다. 새 커널에서 Wi-Fi가 안 될 때 비상용으로 쓴다
    - [x] `M` Multi-purpose USB Networking Framework · `USB_USBNET`\
다른 USB 랜카드와 휴대폰 테더링의 공통 기반이다. 켜면 아래에 항목이 더 나온다
    - [x] `N` ASIX AX88xxx Based USB 2.0 Ethernet Adapters · `USB_NET_AX8817X`\
옛 ASIX USB 2.0 랜카드용이다
    - [x] `N` ASIX AX88179/178A USB 3.0/2.0 to Gigabit Ethernet · `USB_NET_AX88179_178A`\
ASIX 기가비트 USB 랜카드용이다. 이 제품을 쓰면 M 그대로 둔다
    - [x] `N` NetChip 1080 based cables (Laplink, ...) · `USB_NET_NET1080`\
컴퓨터 두 대를 잇던 옛 USB 케이블용이다
    - [x] `M` Host for RNDIS and ActiveSync devices · `USB_NET_RNDIS_HOST`\
안드로이드 휴대폰의 USB 테더링에 필요하다
    - [x] `N` Simple USB Network Links (CDC Ethernet subset) · `USB_NET_CDC_SUBSET`\
이것도 컴퓨터끼리 잇던 옛 USB 케이블용이다
    - [x] `N` Sharp Zaurus (stock ROMs) and compatible · `USB_NET_ZAURUS`\
옛 샤프 PDA용이다
  - [x] **Wireless LAN** 메뉴. 이 노트북의 Wi-Fi 칩은 Realtek이니 Realtek devices만 남긴다
    - [x] `N` Atheros/Qualcomm devices · `WLAN_VENDOR_ATH`\
퀄컴 계열 Wi-Fi 칩용이다
    - [x] `N` Broadcom devices · `WLAN_VENDOR_BROADCOM`\
Broadcom Wi-Fi 칩용이다
    - [x] `N` Intel devices · `WLAN_VENDOR_INTEL`\
인텔 Wi-Fi 칩용이다. CPU가 인텔이어도 Wi-Fi 칩은 Realtek이라 필요 없다
    - [x] `N` Marvell devices · `WLAN_VENDOR_MARVELL`\
Marvell Wi-Fi 칩용이다
    - [x] `N` MediaTek devices · `WLAN_VENDOR_MEDIATEK`\
MediaTek Wi-Fi 칩용이다
    - [x] `N` Microchip devices · `WLAN_VENDOR_MICROCHIP`\
개발 보드에 쓰는 Microchip Wi-Fi 칩용이다
    - [x] `N` NXP devices · `WLAN_VENDOR_NXP`\
자동차와 소형 기기에 쓰는 NXP Wi-Fi 칩용이다
    - [x] `N` Ralink devices · `WLAN_VENDOR_RALINK`\
지금은 MediaTek이 된 Ralink의 옛 Wi-Fi 칩용이다
    - [x] `N` Redpine Signals Inc devices · `WLAN_VENDOR_RSI`\
소형 기기에 쓰는 Redpine Wi-Fi 칩용이다
    - [x] `N` STMicroelectronics devices · `WLAN_VENDOR_ST`\
STMicroelectronics의 옛 Wi-Fi 칩용이다
    - [x] `N` Texas Instrument devices · `WLAN_VENDOR_TI`\
개발 보드와 소형 기기에 쓰는 TI Wi-Fi 칩용이다
    - [x] `N` ZyDAS devices · `WLAN_VENDOR_ZYDAS`\
옛 ZyDAS USB 무선랜카드용이다
    - [x] `N` Quantenna wireless cards support · `WLAN_VENDOR_QUANTENNA`\
공유기에 쓰는 Quantenna Wi-Fi 칩용이다
- [x] **Input device support** 메뉴
  - [x] **Joysticks/Gamepads** 메뉴
    - [x] `M` Xbox gamepad support · `JOYSTICK_XPAD`\
USB로 연결하는 Xbox 패드와 호환 패드에 필요하다
    - [x] `Y` Xbox gamepad rumble support · `JOYSTICK_XPAD_FF`\
위 패드의 진동을 켠다
  - [x] `N` Tablets · `INPUT_TABLET`\
옛 펜 태블릿용이다. 요즘 와콤 제품은 여기가 아니라 4번 표를 본다
  - [x] `N` Touchscreens · `INPUT_TOUCHSCREEN`\
터치스크린 화면용 드라이버 모음이다. 터치패드와는 상관없다
  - [x] **Hardware I/O ports** 메뉴
    - [x] `N` Raw access to serio ports · `SERIO_RAW`\
키보드 포트의 신호를 가공하지 않고 열어 준다. 디버깅용이다
- [x] **Character devices** 메뉴
  - [x] `N` Automatically load TTY Line Disciplines · `LDISC_AUTOLOAD`\
오래된 터미널 모듈을 일반 사용자도 불러올 수 있게 하는 기능이다. 보안을 위해 막는다
  - [ ]
  - [x] **Serial drivers** 메뉴
    - [x] `N` 8250/16550 and compatible serial support · `SERIAL_8250`\
옛 시리얼 포트용이다. 이 노트북에는 그 포트가 없다
  - [x] `N` Non-standard serial port support · `SERIAL_NONSTANDARD`\
산업용 시리얼 카드용이다
  - [x] `N` Serial device bus · `SERIAL_DEV_BUS`\
시리얼로 붙은 내부 장치용이다. 주로 휴대폰과 태블릿에 있다
  - [x] `N` Virtio console · `VIRTIO_CONSOLE`\
가상머신 안에서 쓰는 콘솔이다
- [x] **I2C support → I2C Hardware Bus support** 메뉴. 나머지는 터치패드 등에 필요하니 남긴다
  - [x] `N` Intel Baytrail I2C semaphore support · `I2C_DESIGNWARE_BAYTRAIL`\
옛 인텔 태블릿(Bay Trail)의 전원 칩용이다
- [x] `N` I3C support · `I3C`\
I2C의 다음 세대 규격이다. 이 노트북에는 이것을 쓰는 장치가 없다
- [x] `N` SPI support · `SPI`\
칩끼리 잇는 통신 규격이다. 이 노트북에서는 BIOS 칩을 읽는 데만 쓰이고 있었다
- [x] **Pin controllers** 메뉴
  - [x] `N` AMD GPIO pin control · `PINCTRL_AMD`\
AMD 노트북용이다
  - [x] **Intel pinctrl drivers** 메뉴. Alder Lake 항목은 이 노트북이 쓰니 남긴다
    - [x] `N` Intel Baytrail GPIO pin control · `PINCTRL_BAYTRAIL`\
옛 인텔 태블릿(Bay Trail)용이다
    - [x] `N` Intel Cherryview/Braswell pinctrl and GPIO driver · `PINCTRL_CHERRYVIEW`\
옛 인텔 태블릿(Cherry Trail)용이다
- [x] **Power supply class support** 메뉴
  - [x] `N` Samsung SDI batteries · `BATTERY_SAMSUNG_SDI` (선택)\
삼성 휴대폰 배터리의 정보다. 노트북 배터리와는 상관없다
- [x] `N` Watchdog Timer Support · `WATCHDOG`\
컴퓨터가 멈추면 자동으로 다시 켜는 장치다. 사람이 옆에 없는 서버용이다
- [x] **Multifunction device drivers** 메뉴. Intel Low Power Subsystem 항목은 터치패드에 필요하니 남긴다
  - [x] `N` X-Powers AXP series PMICs with I2C · `MFD_AXP20X_I2C`\
저가 태블릿의 전원 칩용이다
  - [x] `N` Support for Crystal Cove PMIC · `INTEL_SOC_PMIC`\
옛 인텔 태블릿(Bay Trail)의 전원 칩용이다
  - [x] `N` Support for Intel Cherry Trail Whiskey Cove PMIC · `INTEL_SOC_PMIC_CHTWC`\
옛 인텔 태블릿(Cherry Trail)의 전원 칩용이다
  - [x] `N` Support for Intel Cherry Trail Dollar Cove TI PMIC · `INTEL_SOC_PMIC_CHTDC_TI`\
같은 태블릿의 다른 전원 칩용이다
  - [x] `N` Intel PMC Driver for Broxton · `MFD_INTEL_PMC_BXT`\
저가형 인텔 CPU(Apollo Lake)의 전원 관리용이다
- [x] `N` Remote Controller support · `RC_CORE`\
적외선 리모컨용이다
- [x] **CEC support** 메뉴
  - [x] `N` HDMI CEC drivers · `MEDIA_CEC_SUPPORT` (선택)\
HDMI 선으로 TV를 켜고 끄는 기능(CEC)의 어댑터용이다
- [ ] **Multimedia support** 메뉴
  - [x] **Media device types** 메뉴. Cameras and video grabbers는 웹캠용이니 남긴다
    - [x] `N` Analog TV · `MEDIA_ANALOG_TV_SUPPORT`\
아날로그 TV 수신 카드용이다
    - [x] `N` Digital TV · `MEDIA_DIGITAL_TV_SUPPORT`\
디지털 TV 수신 카드용이다
    - [x] `N` AM/FM radio receivers/transmitters · `MEDIA_RADIO_SUPPORT`\
라디오 수신기용이다
    - [x] `N` Platform-specific devices · `MEDIA_PLATFORM_SUPPORT`\
휴대폰과 보드에 내장된 카메라 장치용이다
    - [x] `N` Test drivers · `MEDIA_TEST_SUPPORT`\
가짜 카메라를 만드는 테스트용이다
  - [x] **Media drivers** 메뉴. Media USB Adapters는 웹캠용이니 남긴다
    - [x] `N` Media PCI Adapters · `MEDIA_PCI_SUPPORT`\
PC 안에 꽂는 영상 캡처 카드용이다
  - [x] **Media ancillary drivers** 메뉴
    - [x] `N` Camera sensor devices · `VIDEO_CAMERA_SENSOR`\
휴대폰과 태블릿의 카메라 센서용이다. 이 노트북의 웹캠은 USB 방식이라 필요 없다
    - [x] `N` Lens drivers · `VIDEO_CAMERA_LENS`\
그런 카메라의 초점을 맞추는 드라이버다
- [ ] **Graphics support** 메뉴
  - [x] `N` Auxiliary Display support · `AUXDISPLAY`\
글자만 나오는 작은 LCD 같은 보조 화면용이다
  - [x] `N` /dev/agpgart (AGP Support) · `AGP`\
PCI Express 이전의 옛 그래픽카드 슬롯용이다
  - [x] **Direct Rendering Manager (XFree86 4.1.0 and higher DRI support)** 메뉴. i915는 내장 그래픽용이니 남긴다
    - [x] `N` DRM RAS support · `DRM_RAS` (선택)\
서버용 GPU의 오류를 보고한다
    - [x] `N` Enable DisplayPort CEC-Tunneling-over-AUX HDMI support · `DRM_DISPLAY_DP_AUX_CEC`\
USB-C를 HDMI로 바꾸는 어댑터에서 CEC를 쓰는 기능이다. 화면 출력과는 상관없다
    - [x] `M` QXL virtual GPU · `DRM_QXL`\
가상머신용 그래픽카드지만 꼭 켠다. NVIDIA 드라이버 빌드에 필요한 `DRM_TTM_HELPER`를 대신 켜 준다
    - [x] `N` Intel Xe2 Graphics · `DRM_XE`\
인텔의 새 그래픽용이다. 이 CPU의 내장 그래픽은 i915가 맡는다
  - [x] **Frame buffer Devices → Support for frame buffer device drivers** 메뉴. EFI-based Framebuffer Support는 부팅 화면용이니 남긴다
    - [x] `N` VESA VGA graphics support · `FB_VESA`\
옛 BIOS 방식으로 부팅할 때의 화면용이다. 이 노트북은 UEFI로 부팅한다
  - [x] `N` Bootup logo · `LOGO`\
부팅할 때 나오는 펭귄 그림이다
- [x] `N` Compute Acceleration Framework · `DRM_ACCEL`\
AI 계산 전용 장치(NPU)용이다. i9-14900HX에는 NPU가 없다
- [x] **Sound card support → Advanced Linux Sound Architecture** 메뉴
  - [x] **USB sound devices** 메뉴
    - [x] `M` USB Audio/MIDI driver · `SND_USB_AUDIO`\
USB 헤드셋과 마이크, 오디오 장치에 필요하다
  - [x] `N` ALSA for SoC audio support · `SND_SOC`\
전용 칩(DSP)을 거치는 소리 방식이다. 끄면 모듈 44개가 함께 꺼진다. 이 노트북의 소리는 HD Audio가 맡는다
- [ ] **HID bus support → Special HID drivers** 메뉴. HID Multitouch panels는 터치패드용이니 남긴다
  - [x] `N` Apple Magic Mouse/Trackpad multi-touch support · `HID_MAGICMOUSE`\
애플 매직 마우스와 트랙패드용이다
  - [x] `M` Nintendo Joy-Con, NSO, and Pro Controller support · `HID_NINTENDO`\
닌텐도 스위치의 조이콘과 프로 컨트롤러에 필요하다
  - [x] `Y` Nintendo Switch controller force feedback support · `NINTENDO_FF`\
위 컨트롤러의 진동을 켠다
  - [x] `N` N-Trig touch screen · `HID_NTRIG`\
N-Trig 회사의 옛 터치스크린용이다
  - [x] `M` PlayStation HID Driver · `HID_PLAYSTATION`\
PS4와 PS5 패드에 필요하다
  - [x] `Y` PlayStation force feedback support · `PLAYSTATION_FF`\
위 패드의 진동을 켠다
  - [x] `M` Steam Controller/Deck support · `HID_STEAM`\
Steam을 켜지 않아도 Steam 컨트롤러를 쓸 수 있게 한다
  - [x] `Y` Steam Deck force feedback support · `STEAM_FF`\
위 기기의 진동을 켠다
- [ ] **USB support** 메뉴. 이 노트북의 USB는 모두 xHCI가 맡으니 그것은 남긴다
  - [x] `N` AMD PCI USB host support · `USB_PCI_AMD`\
AMD 칩셋의 USB 문제를 피하는 코드다
  - [x] `N` USB Monitor · `USB_MON` (선택)\
USB로 오가는 데이터를 기록하는 디버깅 기능이다
  - [x] `N` xHCI support for debug capability · `USB_XHCI_DBGCAP` (선택)\
USB 3 포트로 다른 컴퓨터와 이어 디버깅하는 기능이다
  - [x] `N` EHCI HCD (USB 2.0) support · `USB_EHCI_HCD`\
옛 USB 2.0 컨트롤러용이다. USB 2.0 장치는 xHCI에서도 그대로 된다
  - [x] `N` OHCI HCD (USB 1.1) support · `USB_OHCI_HCD`\
더 옛날 USB 1.1 컨트롤러용이다
  - [x] `N` UHCI HCD (most Intel and VIA) support · `USB_UHCI_HCD`\
인텔과 VIA의 옛 USB 1.1 컨트롤러용이다
  - [x] `M` USB Mass Storage support · `USB_STORAGE`\
USB 메모리와 외장 디스크에 필요하다
  - [x] `M` USB Attached SCSI · `USB_UAS`\
빠른 외장 SSD가 제 속도를 내게 한다
  - [x] `N` USB Serial Converter support · `USB_SERIAL`\
USB를 시리얼 포트로 바꾸는 장치용이다. 아두이노 같은 개발 보드를 쓰면 그대로 둔다
  - [x] **USB Type-C Support → USB Type-C Alternate Mode drivers** 메뉴
    - [x] `M` DisplayPort Alternate Mode driver · `TYPEC_DP_ALTMODE`\
USB-C 단자에 모니터나 독을 연결해 화면을 내보낼 때 필요하다
- [x] **MMC/SD/SDIO card support** 메뉴
  - [x] `M` MMC block device driver · `MMC_BLOCK`\
SD 카드를 디스크처럼 읽고 쓰게 해 준다
- [x] `N` Accessibility support · `ACCESSIBILITY`\
점자 장치와, 콘솔을 소리로 읽어 주는 기능용이다. 쓰면 그대로 둔다
- [x] `N` EDAC (Error Detection And Correction) reporting · `EDAC`\
메모리 오류를 보고한다. ECC 메모리를 쓰는 서버용이다
- [x] `N` Virtualization drivers · `VIRT_DRIVERS`\
가상머신 안에서 쓰는 특수 장치용이다
- [x] `N` Virtio drivers · `VIRTIO_MENU`\
가상머신 안에서 쓰는 가상 디스크와 랜카드의 공통 드라이버다
- [ ] `N` VHOST drivers · `VHOST_MENU`\
가상머신의 네트워크를 빠르게 한다. Virtualization을 껐으면 필요 없다
- [x] `N` Staging drivers · `STAGING`\
아직 품질이 검증되지 않은 시험용 드라이버다
- [x] `N` Platform support for Chrome hardware · `CHROME_PLATFORMS`\
크롬북용이다
- [x] `N` Platform support for Mellanox hardware · `MELLANOX_PLATFORM`\
Mellanox 네트워크 장비용이다
- [x] `N` Microsoft Surface Platform-Specific Device Drivers · `SURFACE_PLATFORMS`\
마이크로소프트 서피스용이다
- [x] **X86 Platform Specific Device Drivers** 메뉴. 다른 회사 노트북용을 끄고 Lenovo 것만 켠다
  - [x] `N` Uniwill X86 Platform Specific Device Drivers · `X86_PLATFORM_DRIVERS_UNIWILL`\
Uniwill이 만든 노트북용이다
  - [x] `N` AMD Wifi RF Band mitigations (WBRF) · `AMD_WBRF`\
AMD 노트북에서 Wi-Fi 전파 간섭을 줄인다
  - [x] `N` ASUS WMI Driver · `ASUS_WMI`\
ASUS 노트북용이다. ASUS Armoury도 함께 사라진다
  - [x] `N` Dell X86 Platform Specific Device Drivers · `X86_PLATFORM_DRIVERS_DELL`\
Dell 노트북용이다
  - [x] `N` HP X86 Platform Specific Device Drivers · `X86_PLATFORM_DRIVERS_HP`\
HP 노트북용이다
  - [x] `N` Intel Smart Connect disabling driver · `INTEL_SMARTCONNECT`\
옛 인텔 기술인 Smart Connect를 끄는 드라이버다. 요즘 노트북에는 그 기술이 없다
  - [x] `M` Lenovo Hotkey Utility WMI extras driver · `LENOVO_WMI_HOTKEY_UTILITIES`\
음소거 키의 LED를 켜고 끈다
  - [x] `N` Lenovo WMI Camera Button driver · `LENOVO_WMI_CAMERA`\
카메라 버튼용이다. 이 노트북에서는 쓰이지 않는다. 전에 켰다면 끈다
  - [x] `M` Lenovo GameZone WMI Driver · `LENOVO_WMI_GAMEZONE`\
Fn+Q 성능 모드를 리눅스에서 다루게 해 준다
  - [x] `M` Lenovo Other Mode WMI Driver · `LENOVO_WMI_TUNING`\
팬 속도와 CPU, GPU의 전력 한도를 조절하게 해 준다
  - [x] `N` Intel SCU PCI driver · `INTEL_SCU_PCI` (선택)\
옛 인텔 휴대폰과 소형 기기용이다
- [x] `N` Hardware Spinlock drivers · `HWSPINLOCK` (선택)\
휴대폰 칩 안의 여러 프로세서가 자원을 나눠 쓸 때 쓴다
- [x] **IOMMU Hardware Support** 메뉴. Intel IOMMU는 남긴다
  - [x] `N` AMD IOMMU support · `AMD_IOMMU`\
AMD 컴퓨터에서 장치가 쓰는 메모리를 관리한다
- [x] **Generic Radix Page Table** 메뉴
  - [x] `N` IOMMU page table for 64-bit AMD IOMMU v1 · `IOMMU_PT_AMDV1`\
바로 위 AMD 기능이 쓰던 부품이다
- [x] **Remoteproc drivers** 메뉴
  - [x] `N` Support for Remote Processor subsystem · `REMOTEPROC`\
휴대폰 칩 안의 보조 프로세서를 다룬다
- [ ] `N` DAX: direct access to differentiated memory · `DAX` (선택)\
메모리처럼 동작하는 서버용 저장장치용이다
- [x] `N` On-Chip Interconnect management support · `INTERCONNECT` (선택)\
휴대폰 칩 내부 통로의 속도를 조절한다

## 4. 쓰는 것만 켜기

쓰는 것이 있으면 그 줄만 바꾼다. NAS, QEMU, Docker, ufw, ExpressVPN 공식 앱은 3번에서 ‘쓰면 그대로 둔다’라고 적힌 항목을 끄지 않았어야 한다.

| 쓰는 것 | 메뉴 | 바꿀 항목 |
| --- | --- | --- |
| 로지텍 무선 수신기 | Device Drivers → HID bus support → Special HID drivers | `M` Logitech devices, 그 아래 `M` Logitech receivers full support |
| 블루투스로 연결하는 Xbox 패드 | 같은 메뉴 | `M` Microsoft non-fully HID-compliant devices |
| 펜 태블릿 | 같은 메뉴 | 와콤은 `M` Wacom Intuos/Graphire tablet support (USB), 다른 회사 제품은 `M` UC-Logic |
| 지문 인식 | 없음 | 커널에서 바꿀 것이 없다. 설치와 설정은 7번의 ‘지문 인식’에 있다 |
| 아이폰 USB 테더링 | Device Drivers → Network device support → USB Network Adapters | `M` Apple iPhone USB Ethernet driver |
| zram 스왑 | Device Drivers → Block devices | `M` Compressed RAM block device support, 그 아래 `Y` zstd compression support |
| ISO 파일 | Device Drivers → Block devices | `M` Loopback device support |
| ISO 파일 | File systems → CD-ROM/DVD Filesystems | `M` ISO 9660 CDROM file system support, `M` UDF file system support |
| 윈도우 NTFS 파티션 | File systems → DOS/FAT/EXFAT/NT Filesystems | `M` NTFS Read-Write file system support, 그 아래 `Y` activate support of external compressions lzx/xpress |
| 윈도우에서 포맷한 USB 메모리 | File systems → DOS/FAT/EXFAT/NT Filesystems | FAT32는 `M` VFAT (Windows-95) fs support, exFAT은 `M` exFAT filesystem support, NTFS는 `M` NTFS Read-Write file system support. 3번을 마쳤으면 셋 다 이미 켜져 있다 |
| BitLocker로 잠근 USB 메모리 | Device Drivers | `Y` Multiple devices driver support (RAID and LVM), 그 아래 `M` Device mapper support, `M` Crypt target support, `M` Zero target |
| NAS 공유 폴더 | File systems → Network File Systems | SMB는 `M` SMB3 and CIFS support, NFS는 `M` NFS client support와 `M` NFS client support for NFS version 4 |
| WireGuard VPN | Device Drivers → Network device support | `M` WireGuard secure network tunnel, `M` Universal TUN/TAP device driver support |
| WireGuard VPN | Networking support → Networking options → Network packet filtering framework (Netfilter) | Core Netfilter Configuration에서 `Y` Connection mark tracking support, IP: Netfilter Configuration에서 `M` nf\_tables fib / ip route lookup support, IPv6: Netfilter Configuration에서 `M` nf\_tables fib / ipv6 route lookup support |
| ufw 방화벽 | Networking support → Networking options | 아래 4-1 |
| ExpressVPN 공식 앱 | Networking support → Networking options | 아래 4-1과 4-2 |
| ExpressVPN의 OpenVPN 파일(.ovpn) | Device Drivers → Network device support | `M` Universal TUN/TAP device driver support |
| QEMU 가상머신 | Device Drivers → Network device support | `M` Universal TUN/TAP device driver support |
| Docker | [check-config.sh](https://github.com/moby/moby/blob/master/contrib/check-config.sh)로 확인 | `missing`으로 표시되는 필수 항목 |

### 4-1. ufw 방화벽

ufw는 iptables 규칙을 만들어 넣는 도구다. 그 규칙에 필요한 15개를 화면 순서대로 켠다. 빠진 채로 ufw를 켜면 규칙이 절반만 들어가 인터넷이 끊긴다.

- [ ] **Networking support → Networking options → Network packet filtering framework (Netfilter) → Core Netfilter Configuration** 메뉴
  - [x] `M` Netfilter nf\_tables limit module · `NFT_LIMIT`\
막은 연결의 기록이 너무 많이 쌓이지 않게 횟수를 제한한다
  - [x] `M` Netfilter x\_tables over nf\_tables module · `NFT_COMPAT`\
iptables 명령으로 넣은 규칙을 nftables가 처리하게 한다. 이것을 먼저 켜야 아래 REJECT 항목이 보인다
  - [x] `M` LOG target support · `NETFILTER_XT_TARGET_LOG`\
막은 연결을 시스템 기록(dmesg)에 남긴다
  - [x] `M` “addrtype” address type match support · `NETFILTER_XT_MATCH_ADDRTYPE`\
이 컴퓨터로 온 패킷인지 가린다
  - [x] `M` “comment” match support · `NETFILTER_XT_MATCH_COMMENT`\
`ufw allow OpenSSH`처럼 앱 이름으로 연 규칙에 이름표를 붙인다
  - [x] `M` “conntrack” connection tracking match support · `NETFILTER_XT_MATCH_CONNTRACK`\
내가 시작한 연결의 답인지 가린다. 웹과 게임의 답을 들여보내는 규칙이 이것을 쓴다
  - [x] `M` “hl” hoplimit/TTL match support · `NETFILTER_XT_MATCH_HL`\
IPv6 안내 신호가 같은 네트워크에서 온 것인지 확인한다
  - [x] `M` “limit” match support · `NETFILTER_XT_MATCH_LIMIT`\
맨 위의 limit module과 짝이다. 없으면 ufw를 쓸 때마다 경고가 나온다
  - [x] `M` “multiport” Multiple port match support · `NETFILTER_XT_MATCH_MULTIPORT`\
`ufw allow 80,443/tcp`처럼 포트를 여러 개 한 번에 열 때 쓴다
  - [x] `M` “recent” match support · `NETFILTER_XT_MATCH_RECENT`\
`ufw limit`으로 짧은 시간에 되풀이되는 접속을 막을 때 쓴다
- [x] 한 단계 나와서 **IP: Netfilter Configuration** 메뉴
  - [x] `M` IP tables support (required for filtering/masq/NAT) · `IP_NF_IPTABLES`\
아래 REJECT를 고르려면 켜야 한다
  - [x] `M` REJECT target support · `IP_NF_TARGET_REJECT`\
막은 연결에 곧바로 거절로 답한다
- [x] 한 단계 나와서 **IPv6: Netfilter Configuration** 메뉴
  - [x] `M` IP6 tables support (required for filtering) · `IP6_NF_IPTABLES`\
아래 두 항목을 고르려면 켜야 한다
  - [x] `M` “rt” Routing header match support · `IP6_NF_MATCH_RT`\
보안 문제로 폐기된 옛 IPv6 기능(RH0)을 쓰는 패킷을 버린다
  - [x] `M` REJECT target support · `IP6_NF_TARGET_REJECT`\
IPv6 연결을 거절할 때 쓴다

### 4-2. ExpressVPN 공식 앱

앱의 킬 스위치와 분할 터널링도 iptables 규칙으로 돌아간다. 4-1을 모두 켠 다음 아래 6개를 더 켠다. 앱의 소스는 공개되어 있지 않아서, 설치 구조가 같은 계열사 앱 [PIA의 공개 소스](https://github.com/pia-foss/desktop)를 기준으로 뽑았다.

- [x] **Networking support → Networking options → Network packet filtering framework (Netfilter) → Core Netfilter Configuration** 메뉴
  - [x] `M` nfmark target and match support · `NETFILTER_XT_MARK`\
패킷에 표시를 붙인다. VPN으로 보낼 것과 그냥 보낼 것을 가르는 데 쓴다
  - [x] `M` “SNAT and DNAT” targets support · `NETFILTER_XT_NAT`\
패킷의 주소를 바꾼다. DNS 요청을 정해진 서버로 돌리는 데 쓴다
  - [x] `M` MASQUERADE target support · `NETFILTER_XT_TARGET_MASQUERADE`\
나가는 통로에 맞춰 보내는 쪽 주소를 바꾼다. 분할 터널링에 쓴다
  - [x] `M` “control group” match support · `NETFILTER_XT_MATCH_CGROUP`\
어느 프로그램 묶음이 보낸 패킷인지 가린다. 분할 터널링에 쓴다
  - [x] `M` “owner” match support · `NETFILTER_XT_MATCH_OWNER`\
어느 그룹의 프로그램이 보낸 패킷인지 가린다. 킬 스위치가 VPN 프로그램만 통과시키는 데 쓴다
- [x] 두 단계 나와서 **Networking options** 메뉴의 아래쪽
  - [x] `Y` Network classid cgroup · `CGROUP_NET_CLASSID`\
프로그램 묶음에 번호를 붙인다. 위의 control group match가 이 번호를 본다. 3-16에서 껐던 항목이다

여기까지 마치면 메인 화면에서 Esc를 두 번 누르고 `Yes`를 골라 저장한다.

## 5. 건드리지 말 것

더 줄이고 싶어도 아래는 켜 둔다.

- **부팅:** `BLK_DEV_INITRD`와 `RD_*`, `BLK_DEV_NVME`, `BTRFS_FS`, `VFAT_FS`, `EFI_STUB`, `EFIVAR_FS`, `FB_EFI`
- **로그인 세션:** `CGROUPS`, `NAMESPACES`, `TMPFS_POSIX_ACL`, `INOTIFY_USER`, `FHANDLE`
- **Steam과 Proton:** `IA32_EMULATION`, `USER_NS`, `SECCOMP`, `USERFAULTFD`, `MODIFY_LDT_SYSCALL`, `INPUT_UINPUT`, `HIDRAW`
- **보안의 최소선:** `CPU_MITIGATIONS` 메뉴 전체, `STACKPROTECTOR_STRONG`, `FORTIFY_SOURCE`, `HARDENED_USERCOPY`, `RANDOMIZE_BASE`, `SECURITY_YAMA`, `SECURITY_LANDLOCK`. CPU 취약점 완화는 이 CPU에 해당하는 것만 부팅할 때 적용된다

반대로 아래는 꺼진 채로 둔다.

- `DRM_SIMPLEDRM`, `SYSFB_SIMPLEFB`: Gentoo가 `nvidia-drivers` 문제 때문에 꺼 둔 항목이다
- `PREEMPT_RT`, `DEBUG_MUTEXES`: NVIDIA 드라이버 빌드가 막힌다

## 6. 점검, 빌드, 설치

저장하고 나온 뒤 `/usr/src/linux`에서 그대로 붙여 넣는다. 아무것도 출력되지 않으면 통과다. `빠짐: ...`이 나오면 `make menuconfig`로 돌아가 그 항목을 켠다. 쓰지 않기로 한 장치의 이름이면 무시한다.

```
for s in BLK_DEV_INITRD BLK_DEV_NVME BTRFS_FS VFAT_FS EFI_STUB EFIVAR_FS DEVTMPFS_MOUNT FB_EFI \
  CGROUPS TMPFS_POSIX_ACL INOTIFY_USER FHANDLE IA32_EMULATION USER_NS SECCOMP_FILTER USERFAULTFD NTSYNC INPUT_UINPUT INPUT_JOYDEV \
  MODULES X86_PAT SYSVIPC NO_HZ_IDLE HIGH_RES_TIMERS DRM_I915 DRM_FBDEV_EMULATION DRM_KMS_HELPER DRM_TTM_HELPER NVIDIA_WMI_EC_BACKLIGHT \
  RTW89_8852CE BT_HCIBTUSB BT_HCIBTUSB_RTL SND_HDA_INTEL SND_HDA_CODEC_ALC269 I2C_HID_ACPI HID_MULTITOUCH KEYBOARD_ATKBD USB_XHCI_PCI \
  IDEAPAD_LAPTOP LENOVO_WMI_GAMEZONE LENOVO_WMI_TUNING TYPEC_UCSI UCSI_ACPI TYPEC_DP_ALTMODE USB_VIDEO_CLASS \
  USB_STORAGE USB_UAS MMC_BLOCK EXFAT_FS SND_USB_AUDIO BT_RFCOMM BT_BNEP BT_HIDP UHID FUSE_FS \
  JOYSTICK_XPAD HID_PLAYSTATION HID_NINTENDO HID_STEAM JOYSTICK_XPAD_FF PLAYSTATION_FF NINTENDO_FF STEAM_FF \
  USB_NET_RNDIS_HOST USB_NET_CDC_NCM USB_RTL8152 \
  INIT_ON_ALLOC_DEFAULT_ON KMALLOC_PARTITION_CACHES ZERO_CALL_USED_REGS LIST_HARDENED \
  NF_CONNTRACK NF_TABLES NF_TABLES_INET NFT_CT; do
  grep -q "^CONFIG_$s=[ym]" .config || echo "빠짐: $s"
done
```

4-1(ufw)을 켰으면 이것도 붙여 넣는다.

```
for s in NETFILTER_XTABLES NFT_LIMIT NFT_COMPAT NETFILTER_XT_TARGET_LOG NETFILTER_XT_MATCH_ADDRTYPE \
  NETFILTER_XT_MATCH_COMMENT NETFILTER_XT_MATCH_CONNTRACK NETFILTER_XT_MATCH_HL NETFILTER_XT_MATCH_LIMIT NETFILTER_XT_MATCH_MULTIPORT NETFILTER_XT_MATCH_RECENT \
  IP_NF_TARGET_REJECT IP6_NF_MATCH_RT IP6_NF_TARGET_REJECT; do
  grep -q "^CONFIG_$s=[ym]" .config || echo "빠짐: $s"
done
```

4-2(ExpressVPN 공식 앱)까지 켰으면 이것도 붙여 넣는다.

```
for s in TUN WIREGUARD NFT_NAT IP_MULTIPLE_TABLES IPV6_MULTIPLE_TABLES \
  NETFILTER_XT_MARK NETFILTER_XT_NAT NETFILTER_XT_TARGET_MASQUERADE NETFILTER_XT_MATCH_CGROUP \
  NETFILTER_XT_MATCH_OWNER CGROUP_NET_CLASSID; do
  grep -q "^CONFIG_$s=[ym]" .config || echo "빠짐: $s"
done
```

아래 두 숫자로도 볼 수 있다. 161과 1484는 7.3.11에서 3번을 모두 하고 4번은 하나도 켜지 않았을 때만 나오는 숫자다. (선택) 40개를 건너뛰었으면 뒤의 숫자가 1534다. 남겨 둔 항목, 4번에서 켠 항목, 커널 버전에 따라 달라지므로, 숫자가 달라도 위의 점검 명령에서 아무것도 나오지 않았으면 빌드해도 된다.

```
grep -c '=m$' .config
grep -c '=y$' .config
```

통과하면 빌드하고 설치한다.

```
make -j32
make modules_install
emerge -a @module-rebuild
make install
```

셋째 줄은 NVIDIA 모듈을 새 커널에 맞춰 다시 빌드한다. 마지막 `make install`은 dist-bin을 설치할 때와 같은 installkernel을 거치므로, initramfs와 부트 항목도 같은 방식으로 만들어진다.

## 7. 부팅 후 확인

GRUB의 `Advanced options for Gentoo GNU/Linux`에서 `-almagentoo`로 끝나는 커널을 고른다. 고르지 않으면 목록 맨 위의 커널로 부팅된다.

```
uname -r
ls -l /dev/ntsync
cat /sys/firmware/acpi/platform_profile_choices
nvidia-smi
```

순서대로 `7.3.11-gentoo-r1-almagentoo`, `/dev/ntsync`, `low-power balanced performance`가 들어 있는 줄, 그래픽카드 표가 나오면 된다.

아래 목록은 `hwcheck.c`로 한 번에 검사할 수 있다. 파일이 있는 폴더에서 일반 사용자로 실행한다. 검사에 쓰는 명령이 없으면 `emerge --ask --oneshot`으로 먼저 설치한다.

```
gcc -O2 -Wall -o hwcheck hwcheck.c -lm
./hwcheck
```

`./hwcheck 5`처럼 번호를 붙이면 목록에서 그 순서의 항목만 검사한다. `./hwcheck -a`는 묻거나 기다리지 않고, 자동으로 알 수 있는 것만 검사한다.

- [x] Wi-Fi, 블루투스
  - Wi-Fi: `lspci -k`의 Wi-Fi 카드 아래에 `Kernel driver in use: rtw89_8852ce`가 나오고, 웹페이지가 열린다
  - 블루투스: `bluetoothctl show`에 `Powered: yes`가 나오고, 이어폰이나 마우스가 연결된다
- [x] 스피커, 마이크, 웹캠
  - 스피커: `speaker-test -c 2 -t wav -l 1`을 실행하면 왼쪽과 오른쪽에서 번갈아 소리가 난다
  - 마이크: `arecord -f cd -d 5 /tmp/mic.wav && aplay /tmp/mic.wav`를 실행하고 말하면, 5초 뒤에 그 소리가 다시 들린다
  - 웹캠: `ls /dev/video*`에 장치가 나오고, 브라우저에서 화면이 보인다. 카메라 차단 스위치가 있으면 먼저 연다
- [x] 화면 밝기, Fn+Q, 터치패드
  - 화면 밝기: `ls /sys/class/backlight`에 항목이 있고, 밝기를 바꾸면 화면이 실제로 변한다
  - Fn+Q: 아래 ‘Fn+Q와 팬 확인’대로 한다
  - 터치패드: 커서 이동, 탭, 두 손가락 스크롤이 된다
- [x] 절전 후 복귀
  - 들어가기: `loginctl suspend`를 실행한다. 안 되면 root로 `echo mem > /sys/power/state`를 실행한다
  - 깨우기: 화면과 팬이 꺼지고 10초쯤 지나면 전원 버튼이나 키보드를 누른다
  - 확인: root로 `dmesg | grep 'PM: suspend'`를 실행해 `suspend entry`와 `suspend exit`가 나오는지 보고, Wi-Fi, 소리, 화면 밝기, `nvidia-smi`를 다시 확인한다
- [ ] 외부 모니터, USB 메모리, SD 카드, 게임패드
  - 외부 모니터: 꽂으면 `grep . /sys/class/drm/card*-*/status`에 `connected`가 하나 늘고, 화면이 나온다
  - USB 메모리: 꽂으면 `lsblk -f`에 `sda1` 같은 이름과 파일 시스템(vfat, exfat, ntfs)이 나온다
  - SD 카드: 넣으면 `lsblk -f`에 `mmcblk0`이 나온다
  - 게임패드: 연결하면 `ls /dev/input/js*`에 장치가 나오고, Steam 설정의 컨트롤러 메뉴에서 버튼이 반응한다
- [x] Steam 게임 하나
  - 게임을 켠 채로 `nvidia-smi`를 실행해 아래쪽 목록에 게임 이름이 나오면 NVIDIA로 돌고 있는 것이다
  - `fuser -v /dev/ntsync`에 프로그램이 나오면 Proton이 ntsync를 쓰고 있는 것이다. 나오지 않아도 게임은 된다
- [ ] GPU 부하와 전력 제한
  - 전력 서비스: `pgrep -l nvidia-powerd`에 이름이 나온다. 나오지 않으면 아래 ‘GPU 전력 제한 풀기’대로 한다
  - GPU 부하: `./hwcheck 7`에서 평균 전력이 55W를 넘어 92W 이상 나온다

**되돌리기:** 문제가 있으면 부트 메뉴에서 `7.3.11-gentoo-dist-bin`을 고른다. `gentoo-kernel-bin` 패키지는 지우지 않는다. 안 되는 장치는 dist-bin에서 `lspci -k`나 `lsmod`로 모듈 이름을 찾아 새 커널에서 켠다.

**커널을 올릴 때:** 8번을 따라 한다.

### Fn+Q와 팬 확인

버튼 색, 팬 속도, 전력 한도는 노트북 안의 제어 칩이 바꾸므로 커널 설정과 상관없이 바뀐다. Lenovo 드라이버는 리눅스가 지금 모드와 팬 회전수를 읽고, 모드를 바꿀 수 있게 한다. 충전기를 꽂고 확인한다.

```
watch -n 1 'cat /sys/firmware/acpi/platform_profile; grep -H . /sys/class/hwmon/hwmon*/fan*_input'
```

Fn+Q를 누를 때 첫 줄이 파랑 `low-power`, 하양 `balanced`, 빨강 `performance`로 바뀌면 버튼과 리눅스가 연결된 것이다. 그 아래 `fan` 줄은 팬 회전수(RPM)다. 다른 터미널에서 CPU를 60초 동안 바쁘게 하고, 파랑보다 빨강에서 회전수가 높은지 본다.

```
seq 32 | xargs -P 32 -I{} timeout 60 yes > /dev/null
```

`fan` 줄이 없으면 이 모델의 펌웨어가 회전수를 알려 주지 않는 것이다. 그때는 CPU를 바쁘게 해 둔 채 root로 아래를 실행해, 파랑과 빨강의 CPU 전력(W)을 비교한다.

```
r=/sys/class/powercap/intel-rapl:0/energy_uj
a=$(cat $r); sleep 10; b=$(cat $r); echo "$(( (b - a) / 10000000 )) W"
```

### GPU 전력 제한 풀기 (nvidia-powerd)

GPU는 기본으로 55W까지만 쓴다. NVIDIA의 `nvidia-powerd` 서비스를 켜면 CPU가 남긴 전력을 넘겨받아 115W까지 쓴다. 충전기를 꽂고 GPU가 바쁠 때만 작동한다([NVIDIA 문서](https://download.nvidia.com/XFree86/Linux-x86_64/535.98/README/dynamicboost.html)). 커널에서 더 켤 것은 없다.

root로 실행한다. `emerge`의 확인 화면에서 `powerd`가 앞에 `-` 없이 나와야 한다. 드라이버 버전이 함께 올라가면 설치한 뒤 재부팅한다.

```
[ -d /etc/portage/package.use ] && F=/etc/portage/package.use/nvidia-drivers || F=/etc/portage/package.use
echo "x11-drivers/nvidia-drivers powerd" >> "$F"
emerge -av1 x11-drivers/nvidia-drivers
rc-update add nvidia-powerd default
rc-service nvidia-powerd start
```

충전기를 꽂고 Fn+Q를 빨강(`performance`)으로 둔 뒤, 일반 사용자로 확인한다.

```
./hwcheck 7
```

3DMark처럼 GPU에 무거운 그림을 34초 동안 그리게 하면서 전력, 클럭, 온도를 보여 준다. 평균이 92W(115W의 80%)를 넘으면 통과다. 서비스를 켜기 전에도 한 번 실행해 두면 차이를 볼 수 있다.

서비스가 돌고 있는데도 전력이 낮으면 충전기를 꽂은 채 재부팅한다. 배터리로 부팅한 뒤 충전기를 꽂으면 GPU가 낮은 전력에 묶이는 [드라이버 버그](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1584)가 보고되어 있다.

### 방화벽 켜기 (ufw)

ufw는 밖에서 먼저 들어오는 연결을 막고, 이 노트북에서 시작한 연결은 그대로 둔다. 4-1을 켜고 빌드한 커널로 부팅한 뒤에 한다. 그 전에 켜서 인터넷이 끊겼으면 root로 `ufw disable`을 실행한다.

다시 빌드해도 커널 이름은 그대로라서 `uname -r`로는 구분되지 않는다. 아래를 실행해 세 줄이 모두 `=m`으로 끝나면 4-1을 켠 커널로 부팅한 것이다.

```
zgrep -E 'NFT_COMPAT|NFT_LIMIT|XT_MATCH_CONNTRACK' /proc/config.gz
```

이제 root로 설치한다. 첫 두 줄은 iptables를 nftables 방식으로도 빌드하게 하는 USE 설정이다. `emerge`의 확인 화면에서 iptables의 `USE`에 `nftables`가 앞에 `-` 없이 나오면 진행한다.

```
[ -d /etc/portage/package.use ] && F=/etc/portage/package.use/iptables || F=/etc/portage/package.use
echo "net-firewall/iptables nftables" >> "$F"
emerge -av net-firewall/iptables net-firewall/ufw
eselect iptables set xtables-nft-multi
iptables -V
```

`iptables -V`에 `(nf_tables)`가 나오면 된다. `eselect`에서 `doesn't appear to be valid`가 나오면 USE 설정이 빠진 채로 설치된 것이니 첫 세 줄부터 다시 한다.

`emerge`가 보여 주는 두 가지 경고는 넘어가도 된다. `NETFILTER_XT_MATCH_STATE`는 ufw의 규칙이 쓰지 않는다. FTP와 NetBIOS 모듈은 옛 방식의 FTP나 Samba를 쓸 때만 필요하다.

이어서 ufw를 켠다.

```
rc-update add ufw boot
rc-service ufw start
ufw status verbose
```

- [x] `Status: active`와 `Default: deny (incoming), allow (outgoing)`가 나온다
- [x] 웹페이지가 열린다
- [ ] 재부팅한 뒤에도 두 가지가 그대로다

Steam 원격 플레이나 SSH처럼 다른 기기가 이 노트북에 접속하는 기능은 막힌다. 쓰려면 그 포트만 연다. 아래는 SSH(22번)를 열고, 다시 닫는 예다.

```
ufw allow 22/tcp
ufw delete allow 22/tcp
```

전에 nftables 규칙(`/root/firewall.nft`)을 넣었으면 지운다. 남아 있으면 ufw에서 연 포트도 막힌다.

```
nft destroy table inet filter
rc-update del nftables default
```

### ExpressVPN 준비

공식 앱과 OpenVPN 파일 중 하나를 고른다.

**공식 앱:** 4-1과 4-2를 켜고 빌드한 커널로 부팅한 뒤, 위의 ufw 설정까지 마치고 설치한다. 앱도 거기서 준비한 iptables를 쓴다. ufw와 앱은 함께 켜 둬도 된다. Gentoo는 [공식 지원 배포판](https://www.expressvpn.com/support/vpn-setup/app-for-linux/)이 아니다. 앱 설치 프로그램이 OpenRC에서 서비스를 제대로 등록하는지는 확인하지 못했다.

**OpenVPN 파일:** 커널에서 더 켤 것이 없다. 앱의 킬 스위치와 분할 터널링은 없다. [설정 페이지의 Manual configuration](https://www.expressvpn.com/support/vpn-setup/manual-config-for-linux-with-openvpn/)에서 쓸 나라의 `.ovpn` 파일을 받고, 같은 화면에 적힌 사용자 이름과 비밀번호를 챙긴 뒤 아래를 따라 한다. 명령은 모두 root로 실행한다.

#### OpenVPN: 설치와 파일 준비

```
emerge -a net-vpn/openvpn
```

받은 `.ovpn` 파일을 vim으로 열어 맨 아래에 세 줄을 붙인다. 파일에 IPv6 설정이 없어서, 인터넷 회선이 IPv6를 지원하면 그 통신이 VPN 밖으로 나갈 수 있다. 세 줄을 넣으면 연결된 동안 IPv6가 막힌다.

```
ifconfig-ipv6 fd15:53b6:dead::2/64 fd15:53b6:dead::1
redirect-gateway ipv6
block-ipv6
```

#### OpenVPN: 그때그때 켜고 끄기

1. `openvpn --config 받은파일.ovpn`을 실행하고 사용자 이름과 비밀번호를 넣는다. `DEPRECATED`가 들어간 줄은 무시해도 된다.
2. `Initialization Sequence Completed`가 나오면 연결된 것이다. 이때부터 브라우저와 Steam을 포함한 노트북의 모든 통신이 VPN으로 나간다. 이 터미널은 열어 둔다.
3. 다른 터미널에서 `curl -4 https://ifconfig.me`를 실행해 집 IP와 다른 주소가 나오는지 본다.
4. 끌 때는 연결한 터미널에서 Ctrl+C를 누른다. DNS도 원래대로 돌아온다.
5. 나라를 바꾸려면 끄고, 그 나라의 `.ovpn` 파일로 다시 실행한다.

#### OpenVPN: 서비스로 등록하기

자주 쓰면 OpenRC 서비스로 등록한다. 한 번만 하면 된다. `tokyo`는 마음대로 정한 이름이다. 먼저 세 줄을 붙인 파일을 복사하고 서비스를 만든다.

```
cp 받은파일.ovpn /etc/openvpn/tokyo.conf
ln -s openvpn /etc/init.d/openvpn.tokyo
```

`vim /etc/openvpn/tokyo.conf`로 열어, `auth-user-pass`라고만 적힌 줄을 이렇게 고친다.

```
auth-user-pass /etc/openvpn/expressvpn.auth
```

`vim /etc/openvpn/expressvpn.auth`로 새 파일을 만들어 첫 줄에 사용자 이름, 둘째 줄에 비밀번호만 적는다. 그리고 두 파일을 root만 읽을 수 있게 한다.

```
chmod 600 /etc/openvpn/tokyo.conf /etc/openvpn/expressvpn.auth
```

이제 이렇게 켜고, 확인하고, 끈다.

```
rc-service openvpn.tokyo start
rc-service openvpn.tokyo status
rc-service openvpn.tokyo stop
```

- `start` 직후의 `has started, but is inactive` 경고는 아직 연결 중이라는 뜻이다. `status`가 `started`로 바뀌어야 VPN으로 나간다.
- 계속 `inactive`면 `openvpn --config /etc/openvpn/tokyo.conf`를 직접 실행해 이유를 본다. `AUTH_FAILED`면 사용자 이름이나 비밀번호가 틀린 것이다.
- 부팅할 때 자동으로 켜려면 `rc-update add openvpn.tokyo default`를 실행한다.
- 다른 나라도 이름만 바꿔 같은 방법으로 등록한다. `expressvpn.auth`는 함께 쓴다. 나라를 바꿀 때는 켜져 있는 것을 먼저 끈다.
- openvpn이 꺼지면 통신은 바로 원래 회선으로 나간다.
- 게임할 때는 끄는 편이 낫다. 게임 통신도 VPN 서버를 거쳐 핑이 늘어난다.

### 지문 인식

전원 버튼에 든 Goodix 지문 센서(`27c6:659a`)를 쓴다. 커널에서 더 켤 것은 없다. 센서는 `libfprint`가 USB로 직접 다루고, Gentoo 안정판 1.94.7이 이 센서를 지원한다.

#### 지문: 설치와 등록

root로 실행한다. `almagest`는 로그인 이름이다. `emerge`의 확인 화면에서 `pam`이 앞에 `-` 없이 나와야 한다.

```
emerge -a sys-auth/fprintd
fprintd-enroll almagest
fprintd-verify almagest
```

등록할 때는 전원 버튼을 누르지 말고 손가락만 12번쯤 댔다 뗀다. 마지막에 `verify-match`가 나오면 된다.

이름을 빼고 root로 등록하면 지문이 root의 것이 되어 `doas`와 SDDM에서 쓸 수 없다. 이때는 root의 지문을 지우고 이름을 넣어 다시 등록한다. 지우지 않으면 `enroll-duplicate`가 나오며 거부된다.

```
fprintd-delete root
fprintd-enroll almagest
```

#### 지문: doas에 쓰기

PAM 파일을 고치는 동안에는 root 터미널을 하나 열어 둔다. 잘못 고쳤을 때 되돌리기 위해서다.

`vim /etc/pam.d/doas`로 열어 첫 `auth` 줄 위에 `pam_fprintd.so` 줄을 넣는다. 파일은 이렇게 된다.

```
#%PAM-1.0
auth            sufficient      pam_fprintd.so timeout=10
auth            include         system-auth
account         include         system-auth
session         include         system-auth
```

다른 터미널에서 `doas id`로 시험한다. 지문이 맞으면 바로 통과하고, 틀리거나 10초 안에 대지 않으면 비밀번호를 묻는다.

#### 지문: 로그인 화면(SDDM)에 쓰기

`vim /etc/pam.d/sddm`으로 열어 `system-login`이 적힌 `auth` 줄 **위에** 두 줄을 넣는다. `auth` 부분은 이렇게 되고, 나머지는 그대로 둔다.

```
auth   [success=1 new_authtok_reqd=1 default=ignore]   pam_unix.so try_first_pass likeauth nullok
auth   sufficient   pam_fprintd.so timeout=10
auth        substack    system-login
-auth       optional    pam_gnome_keyring.so
-auth       optional    pam_kwallet5.so
```

두 줄이 `system-login` 아래에 있으면 지문이 맞아도 로그인되지 않는다.

비밀번호를 치면 평소처럼 로그인된다. 지문으로 들어가려면 비밀번호 칸을 비운 채 Enter를 누르고 손가락을 댄다. 직접 만든 SDDM 테마에서는 지문을 대라는 안내가 나오지 않고, 빈 칸일 때 로그인 버튼은 눌리지 않는다.

- SDDM에서는 지문 실패도 로그인 실패로 센다. 세 번 연속 실패하면 비밀번호가 10분 동안 막힌다. root로 `faillock --user almagest --reset`을 실행하면 바로 풀린다.
- 윈도우에서도 지문을 쓰면 다른 손가락을 등록한다. 같은 손가락이면 센서에 있던 윈도우 쪽 지문이 지워질 수 있다. 손가락은 `fprintd-enroll -f left-index-finger almagest`처럼 고른다.

잘 되는지는 이 세 가지로 확인한다.

- [ ] `fprintd-verify almagest`에서 `verify-match`가 나온다
- [ ] `doas id`가 지문으로 통과된다
- [ ] 로그인 화면에서 빈 칸에 Enter를 누르고 지문으로 들어간다

## 8. 새 버전으로 올릴 때

쓰던 `.config`를 새 소스로 옮겨 빌드한다. 3번과 4번은 다시 하지 않는다. 명령은 root로 실행하고, 버전은 7.3.11에서 7.4.0으로 올릴 때를 예로 적었다.

### 8-1. NVIDIA 확인

7.3에서 7.4로 갈 때처럼 둘째 숫자가 바뀔 때만 한다. 7.4.0에서 7.4.1로 갈 때처럼 끝 숫자만 바뀌면 건너뛴다.

```
emerge --sync
grep MODULES_KERNEL_MAX /var/db/repos/gentoo/x11-drivers/nvidia-drivers/*.ebuild
```

`nvidia-smi`에 나오는 드라이버 버전의 줄을 찾아, 거기 적힌 숫자까지만 올린다. 새 커널이 그보다 높으면 숫자가 바뀔 때까지 기다린다. 2027년 1월 1일에 620.85.02는 `7.4`다.

### 8-2. 설정 옮기기

새 소스는 `emerge -auvDU @world`를 할 때 함께 받아진다. `eselect kernel list`에 없으면 `emerge -a sys-kernel/gentoo-sources`로 받는다. 1번의 `7.3*` 줄은 7.3만 받으므로, 그 줄을 쓰고 있으면 `7.4*`로 적은 줄을 하나 더 넣는다.

```
eselect kernel set linux-7.4.0-gentoo-r1
cd /usr/src/linux
cp ../linux-7.3.11-gentoo-r1/.config .
make oldconfig
```

`make oldconfig`는 새로 생긴 항목만 묻는다. 모두 Enter(기본값)로 넘긴다. 7.4.0에서는 18개쯤이다. 끝나면 6번의 `빠짐:` 점검 명령을 다시 붙여 넣고, 아무것도 나오지 않으면 빌드한다. 6번의 161과 1484는 7.3.11용 숫자라서 비교하지 않는다.

### 8-3. 빌드와 확인

```
make -j32
make modules_install
emerge -a @module-rebuild
make install
grub-mkconfig -o /boot/grub/grub.cfg
```

- `emerge -a @module-rebuild`는 매번 한다. 빼먹으면 새 커널에 NVIDIA 모듈이 없어 화면이 나오지 않을 수 있다.
- 재부팅한 뒤 `uname -r`에 새 버전이 나오는지 보고, 화면, Wi-Fi, 소리를 확인한다.
- 이상이 없는지 확인할 때까지 이전 커널은 지우지 않는다. 문제가 있으면 GRUB의 `Advanced options for Gentoo GNU/Linux`에서 이전 커널을 고른다.

## 확인한 범위

이 노트북의 실제 `.config`(`make localmodconfig` 직후)를 같은 버전의 소스에 넣고, 켜져 있던 메뉴 항목 1,471개를 모두 검토했다. 그다음 커널의 menuconfig 프로그램을 3번에 적힌 순서대로 조작해 339개가 모두 막힘없이 바뀌는 것을 확인했다. 4번 표의 항목도 Docker를 빼고 적힌 메뉴에서 모두 켜졌다.

3번을 마친 설정은 오류 없이 빌드됐고, 커널 이미지는 9MB, 모듈은 29MB였다. NVMe와 btrfs `@` 구조를 따라 만든 UEFI 가상머신에서 initramfs로 부팅됐고, `/efi`와 USB 메모리가 잡혔다. 드라이버 51개 중 50개가 올라왔고, 나머지 `coretemp`는 가상머신에 CPU 온도 센서가 없어서 실패했다. NVIDIA 620.85.02 모듈도 이 커널에 맞게 빌드됐다. 4번 표도 Docker를 빼고 빌드까지 확인했다.

4-1, 4-2와 BitLocker 항목은 이 노트북의 최종 설정 파일에서 출발해 menuconfig로 켜고 빌드했다. 가상머신에서 ufw 0.36.2를 켜자 밖에서 들어오는 연결만 막혔고, `ufw allow 22/tcp`로 연 포트는 열렸다. 4-1이 없는 커널에서는 ufw를 켜는 순간 모든 연결이 끊겼다.

4-2까지 켠 커널에서는 PIA의 방화벽 규칙을 옮긴 명령 170개가 모두 들어갔다. 킬 스위치와 분할 터널링이 패킷을 막고 나눴으며, 킬 스위치는 ufw와 함께 켜도 작동했다. OpenVPN과 WireGuard 터널, 한글 이름 파일이 든 FAT32, exFAT, NTFS USB 메모리, BitLocker USB 메모리도 됐다. ExpressVPN 앱 자체는 설치해 보지 않았다.

OpenVPN 사용법은 ExpressVPN 서버가 아니라 같은 옵션을 쓰는 시험 서버로 확인했다. 4-2까지 켠 커널에서 ufw를 켠 채 OpenVPN 2.7.8로 연결하고 끊었고, Gentoo의 서비스 스크립트도 OpenRC 0.64.4에서 작동했다. IPv6는 세 줄을 넣기 전에는 VPN 밖으로 나갔고, 넣은 뒤에는 막혔다.

지문 인식은 가상 센서와 Gentoo의 PAM 설정으로 시험했다. `doas`와 SDDM용 설정 모두 맞는 지문은 통과시켰고, 틀린 지문은 막았다. 실제 센서에서는 `fprintd-verify`가 되는 것까지 확인했고, 실제 SDDM 화면에서는 시험하지 않았다.

8번은 4-2까지 켠 설정을 7.4.0으로 옮겨 시험했다. 새 항목 18개에 Enter만 눌러도 6번의 점검을 통과했다. 빌드한 커널은 가상머신에서 부팅됐고, ufw와 OpenVPN이 작동했다. NVIDIA 620.85.02 모듈도 이 커널에 맞게 빌드됐다. 소스를 받는 명령은 Portage 3.0.82.2에서 시험용 패키지로 확인했다. Gentoo 패치가 들어간 7.4.0 소스와 실제 노트북에서는 시험하지 않았다.

`hwcheck`는 4-2까지 켠 7.4.0 커널의 가상머신에서 소리, 웹캠, 화면 밝기, 절전, USB 메모리, SD 카드, 게임패드 검사를 시험했다. GPU 부하는 소프트웨어 그래픽 드라이버로 돌렸고, 전력은 620.85.02의 `nvidia-smi`에 가짜 GPU 값을 넣어 시험했다. 실제 NVIDIA GPU와 `nvidia-powerd`로는 시험하지 않았다.

실제 Legion 노트북에서의 동작은 7번 목록으로 직접 확인한다. 게임 FPS는 재지 않았다. 빌드는 GCC 13으로 확인했고, 이 노트북의 GCC 16으로는 확인하지 못했다.

출처: [Linux 7.3 소스](https://github.com/torvalds/linux/tree/v7.3), [Gentoo nvidia-drivers](https://github.com/gentoo/gentoo/tree/master/x11-drivers/nvidia-drivers), [Gentoo ufw](https://github.com/gentoo/gentoo/tree/master/net-firewall/ufw), [KSPP 권장 설정](https://kspp.github.io/Recommended_Settings), [LenovoLegionLinux의 83FD 기록](https://github.com/johnfanv2/LenovoLegionLinux/blob/main/docs/FEATURES_AND_TESTING.md)

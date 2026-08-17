# SPDX-License-Identifier: GPL-2.0-only

obj-$(CONFIG_XIERUSU) += xierusu.o

xierusu-y := core/main.o core/device.o core/policy.o
xierusu-$(CONFIG_XIERUSU_DEBUG) += core/debug.o

ccflags-y += -I$(src)/include


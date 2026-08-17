// SPDX-License-Identifier: GPL-2.0-only

#include <linux/init.h>
#include <linux/module.h>

#include "xierusu_internal.h"

static int __init xierusu_init(void)
{
	int ret;

	ret = xierusu_policy_init();
	if (ret)
		return ret;
	ret = xierusu_device_init();
	if (ret)
		goto err_policy;
	ret = xierusu_debugfs_init();
	if (ret)
		goto err_device;

	pr_info("xierusu: loaded version %s ABI %u\n",
		XIERUSU_VERSION_STRING, XIERUSU_ABI_VERSION);
	return 0;

err_device:
	xierusu_device_exit();
err_policy:
	xierusu_policy_exit();
	return ret;
}

static void __exit xierusu_exit(void)
{
	xierusu_debugfs_exit();
	xierusu_device_exit();
	xierusu_policy_exit();
	pr_info("xierusu: unloaded\n");
}

module_init(xierusu_init);
module_exit(xierusu_exit);

MODULE_DESCRIPTION("XieruSU kernel policy core");
MODULE_AUTHOR("XieruSU contributors");
MODULE_LICENSE("GPL v2");
MODULE_VERSION(XIERUSU_VERSION_STRING);


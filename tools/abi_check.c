// SPDX-License-Identifier: Apache-2.0

#include <stddef.h>
#include <stdio.h>

#include "../kernel/include/uapi/xierusu.h"

_Static_assert(sizeof(struct xierusu_request) == 64,
	       "xierusu_request ABI must remain 64 bytes");
_Static_assert(sizeof(struct xierusu_response) == 64,
	       "xierusu_response ABI must remain 64 bytes");
_Static_assert(sizeof(struct xierusu_exchange) == 128,
	       "xierusu_exchange ABI must remain 128 bytes");
_Static_assert(offsetof(struct xierusu_request, nonce) == 16,
	       "request nonce offset changed");
_Static_assert(offsetof(struct xierusu_response, nonce) == 32,
	       "response nonce offset changed");

int main(void)
{
	printf("XieruSU ABI v%u: request=%zu response=%zu exchange=%zu ioctl=0x%lx\n",
	       XIERUSU_ABI_VERSION,
	       sizeof(struct xierusu_request),
	       sizeof(struct xierusu_response),
	       sizeof(struct xierusu_exchange),
	       (unsigned long)XIERUSU_IOC_EXCHANGE);
	return 0;
}


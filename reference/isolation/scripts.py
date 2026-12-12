# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The script tags of an admin page read on stdin, as reference/isolation/golden.sh
# records them: each opening tag in order, then the text of each inline script
# that sets the client-side media flags or the upload pipeline's settings.
import re
import sys

body = sys.stdin.buffer.read().decode("utf-8", "replace")
out = []
for match in re.finditer(r"<script\b([^>]*)>(.*?)</script>", body, re.S):
    out.append("<script%s>" % match.group(1))
    text = match.group(2)
    if "__clientSideMediaProcessing" in text or "__documentIsolationPolicy" in text or "_wpMediaUploadPipelineSettings" in text:
        out.append(text)
sys.stdout.write("\n".join(out))

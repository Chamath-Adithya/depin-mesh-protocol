"""Recreate the public Ed25519 observation fixture using OpenSSL 3."""
import subprocess
import tempfile
from pathlib import Path


with tempfile.TemporaryDirectory() as tmp:
    directory = Path(tmp)
    key = directory / "fixture.der"
    message = directory / "message"
    # PKCS#8 Ed25519 key prefix followed by the public test seed.
    key.write_bytes(bytes.fromhex("302e020100300506032b657004220420") + bytes([1]) * 32)
    public_der = subprocess.check_output(
        ["openssl", "pkey", "-inform", "DER", "-in", key, "-pubout", "-outform", "DER"]
    )
    assert public_der.startswith(bytes.fromhex("302a300506032b6570032100"))
    assert len(public_der) == 44
    body = b"PEC-PREVIEW1\0" + bytes([1]) * 32 + bytes([2]) * 32 + public_der[12:]
    body += (2**63 - 1).to_bytes(8, "big", signed=True)
    message.write_bytes(body)
    signature = subprocess.check_output(
        ["openssl", "pkeyutl", "-sign", "-rawin", "-keyform", "DER", "-inkey", key, "-in", message]
    )
    assert len(signature) == 64
    print((body + signature).hex())

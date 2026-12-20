#!/usr/bin/env python3
import json, sys
cmd = sys.argv[1] if len(sys.argv)>1 else "health"
print(json.dumps({"runtime":"codex","ok":False,"status":"not-implemented","command":cmd,"note":"adaptador futuro"}))

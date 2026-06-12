#!/usr/bin/env bash
# End-to-end workflow test. Start the server first: cargo run
set -euo pipefail

BASE="${BASE_URL:-http://127.0.0.1:3000}"

extract_code() {
  # Reads the latest dev email code from server stdout (adjust path if needed).
  grep -o 'Verification code: [0-9]*' | tail -1 | awk '{print $3}'
}

echo "1) Create users"
ADMIN=$(curl -s -X POST "$BASE/users" -H 'Content-Type: application/json' \
  -d '{"name":"Admin","email":"admin@example.com","password":"admin123","role":"admin"}')
JAMES=$(curl -s -X POST "$BASE/users" -H 'Content-Type: application/json' \
  -d '{"name":"James Bond","email":"james.bond@example.com","password":"bond007","role":"user"}')
ADMIN_ID=$(echo "$ADMIN" | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')
JAMES_ID=$(echo "$JAMES" | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')

echo "2-4) Admin login + 2FA"
LOGIN=$(curl -s -X POST "$BASE/auth/login" -H 'Content-Type: application/json' \
  -d '{"email":"admin@example.com","password":"admin123"}')
CHALLENGE=$(echo "$LOGIN" | python3 -c 'import sys,json; print(json.load(sys.stdin)["login_challenge_id"])')
echo "   Paste admin code from server log, then press enter"
read -r ADMIN_CODE
ADMIN_TOKEN=$(curl -s -X POST "$BASE/auth/verify-2fa" -H 'Content-Type: application/json' \
  -d "{\"login_challenge_id\":\"$CHALLENGE\",\"code\":\"$ADMIN_CODE\"}" | python3 -c 'import sys,json; print(json.load(sys.stdin)["token"])')

echo "5) Create 5 tasks"
TASK_IDS=()
for i in 1 2 3 4 5; do
  TASK=$(curl -s -X POST "$BASE/tasks" -H "Authorization: Bearer $ADMIN_TOKEN" -H 'Content-Type: application/json' \
    -d "{\"title\":\"Task $i\",\"description\":\"Description $i\"}")
  TASK_IDS+=("$(echo "$TASK" | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')")
done

echo "6) Assign 3 tasks to James Bond"
for i in 0 1 2; do
  curl -s -X POST "$BASE/tasks/${TASK_IDS[$i]}/assign" -H "Authorization: Bearer $ADMIN_TOKEN" \
    -H 'Content-Type: application/json' -d "{\"assignee_id\":\"$JAMES_ID\"}" > /dev/null
done

echo "7-8) James login + 2FA"
JLOGIN=$(curl -s -X POST "$BASE/auth/login" -H 'Content-Type: application/json' \
  -d '{"email":"james.bond@example.com","password":"bond007"}')
JCHALLENGE=$(echo "$JLOGIN" | python3 -c 'import sys,json; print(json.load(sys.stdin)["login_challenge_id"])')
echo "   Paste James code from server log, then press enter"
read -r JAMES_CODE
JAMES_TOKEN=$(curl -s -X POST "$BASE/auth/verify-2fa" -H 'Content-Type: application/json' \
  -d "{\"login_challenge_id\":\"$JCHALLENGE\",\"code\":\"$JAMES_CODE\"}" | python3 -c 'import sys,json; print(json.load(sys.stdin)["token"])')

echo "9) James create task (expect 403)"
curl -s -w "\nHTTP %{http_code}\n" -X POST "$BASE/tasks" -H "Authorization: Bearer $JAMES_TOKEN" \
  -H 'Content-Type: application/json' -d '{"title":"Forbidden task"}'

echo "10-11) view-my-tasks twice"
curl -s -X GET "$BASE/tasks/view-my-tasks" -H "Authorization: Bearer $JAMES_TOKEN" | python3 -m json.tool
curl -s -X GET "$BASE/tasks/view-my-tasks" -H "Authorization: Bearer $JAMES_TOKEN" | python3 -m json.tool

(async function () {
    const input = document.getElementById('roomName');
    const btn = document.getElementById('createRoomBtn');
    const msg = document.getElementById('createRoomMsg');
    const list = document.getElementById('roomList');
    const listMsg = document.getElementById('roomListMsg');
    const userBar = document.getElementById('userBar');

    const LS_KEY = 'pp_user';

    function getUser() {
        try { return JSON.parse(localStorage.getItem(LS_KEY) || 'null'); } catch (_) { return null; }
    }
    function setUser(u) {
        localStorage.setItem(LS_KEY, JSON.stringify(u));
    }
    function clearUser() { localStorage.removeItem(LS_KEY); }

    function renderUserBar() {
        const u = getUser();
        userBar.innerHTML = '';
        if (!u) {
            const label = document.createElement('label');
            label.htmlFor = 'loginName';
            label.textContent = 'Name:';
            const nameInput = document.createElement('input');
            nameInput.id = 'loginName';
            nameInput.placeholder = 'Enter your name';
            const loginBtn = document.createElement('button');
            loginBtn.type = 'button';
            loginBtn.textContent = 'Connect';
            const status = document.createElement('span');
            status.id = 'loginMsg';
            status.className = 'muted';
            status.style.marginLeft = '.5rem';
            loginBtn.addEventListener('click', () => doLogin(nameInput, status));
            nameInput.addEventListener('keydown', (e)=>{ if(e.key==='Enter') doLogin(nameInput, status); });
            userBar.appendChild(label);
            userBar.appendChild(nameInput);
            userBar.appendChild(loginBtn);
            userBar.appendChild(status);
        } else {
            const span = document.createElement('span');
            span.textContent = `${u.name}`;
            const changeBtn = document.createElement('button');
            changeBtn.type = 'button';
            changeBtn.textContent = 'Disconnect';
            changeBtn.style.marginLeft = '.5rem';
            changeBtn.addEventListener('click', () => { clearUser(); renderUserBar(); });
            userBar.appendChild(span);
            userBar.appendChild(changeBtn);
        }
    }

    async function doLogin(nameInput, statusEl) {
        const name = (nameInput.value || '').trim();
        statusEl.style.color = '';
        statusEl.textContent = '';
        if (!name) { statusEl.style.color = '#ef4444'; statusEl.textContent = 'Please enter your name'; return; }
        try {
            const res = await fetch('/api/users', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null; try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.status === 201 && data && data.id) {
                setUser({ id: data.id, name: data.name || name });
                renderUserBar();
                await loadRooms();
                return;
            }
            if (res.status === 409) {
                // User exists: fetch users list and select by name
                const ures = await fetch('/api/users');
                const utext = await ures.text();
                let users = null; try { users = utext ? JSON.parse(utext) : null; } catch (_) {}
                const found = Array.isArray(users) ? users.find(u => u && u.name === name) : null;
                if (found && found.id) {
                    setUser({ id: found.id, name: found.name || name });
                    renderUserBar();
                    await loadRooms();
                    return;
                }
                statusEl.style.color = '#ef4444';
                statusEl.textContent = 'User already exists but could not retrieve it';
            } else {
                statusEl.style.color = '#ef4444';
                statusEl.textContent = (data && data.error) ? data.error : 'Login failed';
            }
        } catch (e) {
            statusEl.style.color = '#ef4444';
            statusEl.textContent = 'Network error during login';
        }
    }

    function fetchWithUser(url, init = {}) {
        const u = getUser();
        const headers = new Headers(init.headers || {});
        if (u && u.id) {
            headers.set('X-User-Id', String(u.id));
            headers.set('X-User-Name', String(u.name || ''));
        }
        return fetch(url, { ...init, headers });
    }

    function renderRooms(rooms) {
        // Clear current list
        list.innerHTML = '';
        if (!Array.isArray(rooms) || rooms.length === 0) {
            listMsg.style.color = '';
            listMsg.textContent = 'No rooms yet. Create the first one!';
            return;
        }
        listMsg.textContent = '';
        for (const r of rooms) {
            const li = document.createElement('li');
            const div = document.createElement('div');
            const name = r && r.name ? r.name : '(unnamed)';
            const id = r && r.id ? r.id : '';

            div.className = 'flex-div';

            // Anchor to open the room page
            const a = document.createElement('a');
            a.href = id ? `/room/${encodeURIComponent(id)}` : '#';
            a.textContent = `${name}`;
            a.className = 'room-name'
            if (!id) a.style.pointerEvents = 'none';

            // Delete button
            const del = document.createElement('button');
            del.type = 'button';
            del.textContent = 'Delete';
            del.className = 'delete-room'
            del.addEventListener('click', async function (e) {
                e.preventDefault();
                e.stopPropagation();
                if (!id) return;
                const confirmMsg = `Delete room "${name}"${id ? ` [${id}]` : ''}?`;
                const ok = window.confirm(confirmMsg);
                if (!ok) return;
                try {
                    const res = await fetch(`/api/room/${encodeURIComponent(id)}`, { method: 'DELETE' });
                    if (res.ok) {
                        // Refresh list after deletion
                        loadRooms();
                    } else {
                        const t = await res.text();
                        let d = null; try { d = t ? JSON.parse(t) : null; } catch (_) {}
                        alert(d && d.error ? d.error : `Failed to delete room (status ${res.status})`);
                    }
                } catch (_) {
                    alert('Network error while deleting room');
                }
            });

            div.appendChild(a);
            div.appendChild(del);
            li.appendChild(div);
            list.appendChild(li);
        }
    }

    async function loadRooms() {
        listMsg.style.color = '';
        listMsg.textContent = 'Loading rooms…';
        try {
            const res = await fetchWithUser('/api/room');
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.ok) {
                renderRooms(data || []);
            } else {
                listMsg.style.color = '#ef4444';
                const err = data && data.error ? data.error : `Failed to load rooms (status ${res.status})`;
                listMsg.textContent = err;
                list.innerHTML = '';
            }
        } catch (e) {
            listMsg.style.color = '#ef4444';
            listMsg.textContent = 'Network error while loading rooms';
            list.innerHTML = '';
        }
    }

    async function createRoom() {
        msg.textContent = '';
        const name = (input.value || '').trim();
        if (!name) {
            msg.style.color = '#ef4444';
            msg.textContent = 'Please enter a room name';
            return;
        }
        btn.disabled = true;
        try {
            const res = await fetchWithUser('/api/room', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}

            if (res.status === 201) {
                msg.style.color = '#22c55e';
                msg.textContent = 'Room created' + (data && data.name ? `: ${data.name}` : '');
                input.value = '';
                // Refresh room list
                loadRooms();
            } else if (res.status === 409) {
                msg.style.color = '#ef4444';
                const err = data && data.error ? data.error : 'Room already exists';
                msg.textContent = err;
            } else {
                msg.style.color = '#ef4444';
                msg.textContent = 'Failed to create room' + (data && data.error ? `: ${data.error}` : '');
            }
        } catch (e) {
            msg.style.color = '#ef4444';
            msg.textContent = 'Network error while creating room';
        } finally {
            btn.disabled = false;
        }
    }

    btn.addEventListener('click', createRoom);
    input.addEventListener('keydown', function (e) {
        if (e.key === 'Enter') createRoom();
    });
    // Initial auth and load
    renderUserBar();
    if (getUser()) {
        await loadRooms();
    } else {
        listMsg.textContent = 'Please login to view rooms';
    }
})();

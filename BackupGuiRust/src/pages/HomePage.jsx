// src/pages/HomePage.jsx

import React, { useState } from 'react';
import 'bootstrap/dist/css/bootstrap.min.css';
import { Container, ListGroup, Button } from 'react-bootstrap';
import DarkModeTable from '../components/DarkModeTable';
import Row from 'react-bootstrap/Row';
import Col from 'react-bootstrap/Col';
import MyFormComponent from '../components/MyFormComponent';
import LanguageComponent from '../components/LanguageComponent';
import InfoModal from '../components/InfoModal'; // Importa il componente del modal

const HomePage = ({ destination, handleAddDestination, setSelectedPreferences, updatePreferencesForPath, setPreferences, showToast, saveSettings, language, updateLanguage, preferences, selectedPreferences, handleAddPath, handleAddDirectoryPath, handleRemovePath, handleReset, handleSelectPreference, handleRemoveDestination, preferences_btns, updatePreferencesBtns }) => {
  const [showInfoModal, setShowInfoModal] = useState(false);

  const handleShowInfoModal = () => setShowInfoModal(true);
  const handleCloseInfoModal = () => setShowInfoModal(false);

  const confirmSettings = async () => {
    try {
      await saveSettings();
      showToast.success("Settings saved successfully!"); // Mostra la notifica di successo
    } catch (error) {
      showToast.error("Error saving settings.");
    }
  };

  return (
    <Container className="mt-5">
      <Row className='firstRow'>
        <Col><h2 className='title'>{language === "EN" ? "Backup Configuration" : "Configurazione Backup"}</h2></Col>
        <Col className='d-flex justify-content-end align-items-end'>
          <div className='d-flex align-items-center'>
            <LanguageComponent language={language} updateLanguage={updateLanguage} />
            <Button variant="outline-light" className="ml-2 pulsanteInfo" onClick={handleShowInfoModal}>
              <i className="bi bi-info-circle"></i>
            </Button>
          </div>
        </Col>
      </Row>
      <Row>
        <Col xs={6}>
          <DarkModeTable destination={destination} handleAddDestination={handleAddDestination} setSelectedPreferences={setSelectedPreferences} selectedPreferences={selectedPreferences} language={language} preferences={preferences} handleAddPath={handleAddPath} handleRemovePath={handleRemovePath} handleAddDirectoryPath={handleAddDirectoryPath} handleSelectPreference={handleSelectPreference} handleRemoveDestination={handleRemoveDestination}/>
        </Col>
        <Col xs={6}>
          <MyFormComponent selectedPreferences={selectedPreferences} updatePreferencesForPath={updatePreferencesForPath} setPreferences={setPreferences} preferences={preferences} saveSettings={confirmSettings} language={language} handleReset={handleReset} preferences_btns={preferences_btns} updatePreferencesBtns={updatePreferencesBtns}/>
        </Col>
      </Row>
      <InfoModal language={language} show={showInfoModal} handleClose={handleCloseInfoModal} /> {/* Aggiungi il modal */}
    </Container>
  );
};

export default HomePage;
